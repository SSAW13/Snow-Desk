// Windows.Media.Control, available since Windows 10 build 17763.
// All interface references stay on the window thread. Never wait for an
// async operation here: an unresponsive media app must not freeze the tray.
use super::H;
use core::mem::transmute;

#[link(name = "combase", kind = "raw-dylib")]
extern "system" {
    fn RoInitialize(mode: u32) -> i32;
    fn RoGetActivationFactory(name: H, iid: *const u32, out: *mut H) -> i32;
    fn WindowsCreateString(s: *const u16, n: u32, out: *mut H) -> i32;
    fn WindowsGetStringRawBuffer(s: H, n: *mut u32) -> *const u16;
    fn WindowsDeleteString(s: H) -> i32;
}

struct Com(H);
impl Drop for Com {
    fn drop(&mut self) {
        unsafe {
            let release: unsafe extern "system" fn(H) -> u32 = transmute(self.slot(2));
            release(self.0);
        }
    }
}
impl Com {
    unsafe fn slot(&self, i: usize) -> H {
        *(*(self.0 as *const *const H)).add(i)
    }
    unsafe fn get<T: Default>(&self, i: usize) -> Option<T> {
        let call: unsafe extern "system" fn(H, *mut T) -> i32 = transmute(self.slot(i));
        let mut result = T::default();
        (call(self.0, &mut result) >= 0).then_some(result)
    }
    unsafe fn object(&self, i: usize) -> Option<Self> {
        self.get::<H>(i).filter(|p| *p != 0).map(Com)
    }
    unsafe fn text(&self, index: usize, out: &mut [u16]) {
        out.fill(0);
        if let Some(s) = self.get::<H>(index) {
            let mut n = 0;
            let ptr = WindowsGetStringRawBuffer(s, &mut n);
            if !ptr.is_null() {
                ptr.copy_to_nonoverlapping(out.as_mut_ptr(), (n as usize).min(out.len() - 1));
            }
            WindowsDeleteString(s);
        }
    }
    unsafe fn pending(&self) -> bool {
        // IAsyncInfo::Status (Started = 0).
        let iid = [0x00000036u32, 0, 0xc0, 0x46000000];
        let query: unsafe extern "system" fn(H, *const u32, *mut H) -> i32 =
            transmute(self.slot(0));
        let mut p = 0;
        if query(self.0, iid.as_ptr(), &mut p) < 0 || p == 0 {
            return false;
        }
        Com(p).get::<i32>(7) == Some(0)
    }
}
unsafe fn request() -> Option<Com> {
    let class = "Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager";
    let mut name = [0u16; 96];
    for (i, c) in class.encode_utf16().enumerate() {
        name[i] = c;
    }
    let mut s = 0;
    if WindowsCreateString(name.as_ptr(), class.len() as u32, &mut s) < 0 {
        return None;
    }
    // IGlobalSystemMediaTransportControlsSessionManagerStatics
    let iid = [0x2050c4eeu32, 0x57de11a0, 0x7cc9d7ae, 0x45823370];
    let mut p = 0;
    let hr = RoGetActivationFactory(s, iid.as_ptr(), &mut p);
    WindowsDeleteString(s);
    if hr < 0 || p == 0 {
        return None;
    }
    Com(p).object(6)
}

#[derive(Default)]
pub struct Media {
    request: Option<Com>,
    manager: Option<Com>,
    session: Option<Com>,
    source: [u16; 32],
    metadata: Option<Com>,
    command: Option<Com>,
    last: u32,
    pub playing: bool,
    pub held: bool,
    pub title: [u16; 32],
    pub artist: [u16; 32],
}
impl Media {
    pub unsafe fn new() -> Option<Self> {
        if RoInitialize(0) < 0 {
            return None;
        }
        Some(Self {
            request: Some(request()?),
            ..Self::default()
        })
    }
    pub fn supported(&self) -> bool {
        self.manager.is_some()
    }
    pub unsafe fn initializing(&mut self) -> bool {
        if let Some(op) = self.request.as_ref() {
            if op.pending() {
                return true;
            }
            self.manager = op.object(8);
            self.request = None;
        }
        false
    }
    pub unsafe fn tick(&mut self, now: u32) {
        if self.command.as_ref().is_some_and(|op| !op.pending()) {
            self.command = None;
        }
        let Some(manager) = self.manager.as_ref() else {
            return;
        };
        let current = manager.object(6);
        // The same app may return a fresh COM wrapper on each poll.
        let mut source = [0; 32];
        if let Some(session) = &current {
            session.text(6, &mut source);
        }
        if source != self.source || current.is_some() != self.session.is_some() {
            self.source = source;
            self.metadata = None;
            self.held = false;
            self.title.fill(0);
            self.artist.fill(0);
            self.last = 0;
        }
        self.session = current;
        let was_playing = self.playing;
        self.playing = false;
        let Some(session) = self.session.as_ref() else {
            return;
        };
        let status = session.object(9).and_then(|o| o.get::<i32>(7));
        self.playing = status == Some(4);
        if self.playing && !was_playing {
            self.held = false;
        }
        if !self.playing {
            self.held &= matches!(status, Some(3 | 5));
            if !self.held {
                self.title.fill(0);
                self.artist.fill(0);
            }
            self.last = 0;
            self.metadata = None;
            return;
        }
        if let Some(op) = self.metadata.as_ref() {
            if op.pending() {
                return;
            }
            if let Some(props) = op.object(8) {
                props.text(6, &mut self.title);
                props.text(9, &mut self.artist);
            } else {
                self.title.fill(0);
            }
            self.metadata = None;
        }
        if self.last == 0 || now.wrapping_sub(self.last) >= 1000 {
            self.metadata = session.object(7);
            self.last = now;
        }
    }
    pub unsafe fn control(&mut self, index: i32) {
        let Some(session) = self.session.as_ref() else {
            return;
        };
        // Previous, play/pause, next. Keep the card until playback resumes or the session ends.
        let slot = match index {
            0 => 17,
            1 => {
                if self.playing {
                    11
                } else {
                    10
                }
            }
            2 => 16,
            _ => return,
        };
        self.command = session.object(slot);
        if slot == 11 && self.command.is_some() {
            self.held = true;
        }
        self.last = 0;
    }
}
