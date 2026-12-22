use super::*;
use media::Media;
#[link(name = "user32", kind = "raw-dylib")]
extern "system" {
    fn DrawTextW(dc: H, text: *const u16, n: i32, r: *mut i32, flags: u32) -> i32;
    fn InvalidateRect(h: H, r: H, erase: i32) -> i32;
    fn FillRect(dc: H, r: *const i32, brush: H) -> i32;
    fn SetWindowRgn(h: H, region: H, redraw: i32) -> i32;
    fn WindowFromPoint(point: i64) -> H;
    fn SystemParametersInfoA(action: u32, param: u32, data: *mut i32, flags: u32) -> i32;
}
#[link(name = "gdi32", kind = "raw-dylib")]
extern "system" {
    fn CreateSolidBrush(color: u32) -> H;
    fn DeleteObject(obj: H) -> i32;
    fn CreateRoundRectRgn(x: i32, y: i32, r: i32, b: i32, w: i32, h: i32) -> H;
    fn CreateFontA(
        height: i32,
        width: i32,
        e: i32,
        o: i32,
        weight: i32,
        i: u32,
        u: u32,
        s: u32,
        charset: u32,
        op: u32,
        cp: u32,
        q: u32,
        p: u32,
        face: S,
    ) -> H;
}
pub static mut WINDOW: H = 0;
static mut MEDIA: Option<Media> = None;
static mut HOVER: bool = false;
static mut LAST_POLL: u32 = 0;
const WIDTH: i32 = 240;
const HEADER: i32 = 56;
const OPEN: i32 = 100;

const PREF: S = c"PlayerEnabled".as_ptr().cast();
static mut ENABLED: bool = true;

pub unsafe fn supported() -> bool {
    WINDOW != 0
        && (&*(&raw const MEDIA))
            .as_ref()
            .is_some_and(Media::supported)
}
pub unsafe fn menu_flags() -> u32 {
    if !supported() {
        1
    } else if ENABLED {
        8
    } else {
        0
    }
}
pub unsafe fn toggle() {
    if !supported() {
        return;
    }
    ENABLED = !ENABLED;
    let value = ENABLED as u32;
    RegSetKeyValueA(KEY, PATH, PREF, 4, (&value as *const u32).cast(), 4);
    if ENABLED {
        LAST_POLL = GetTickCount().wrapping_sub(300);
        SetTimer(BUTTON, 2, 100, 0);
        tick();
    } else {
        KillTimer(BUTTON, 2);
        HOVER = false;
        ShowWindow(WINDOW, 0);
    }
}
pub unsafe fn init(instance: H) {
    let mut value = 1u32;
    let mut len = 4;
    if RegGetValueA(
        KEY,
        PATH,
        PREF,
        16,
        0,
        (&mut value as *mut u32).cast(),
        &mut len,
    ) == 0
    {
        ENABLED = value != 0;
    }
    let Some(media) = Media::new() else { return };
    MEDIA = Some(media);
    WINDOW = CreateWindowExA(
        0x08000080,
        CLASS,
        c"Now playing".as_ptr().cast(),
        0x80000000,
        0,
        0,
        WIDTH,
        HEADER,
        0,
        0,
        instance,
        0,
    );
    if WINDOW != 0 {
        SetTimer(BUTTON, 2, 100, 0);
    }
}
pub unsafe fn tick() {
    let Some(m) = (&mut *(&raw mut MEDIA)).as_mut() else {
        return;
    };
    if m.initializing() {
        return;
    }
    if !m.supported() || !ENABLED {
        KillTimer(BUTTON, 2);
        return;
    }
    let now = GetTickCount();
    let poll = now.wrapping_sub(LAST_POLL) >= 300;
    if poll {
        m.tick(now);
        LAST_POLL = now;
    }
    let mut pos = [0i32; 2];
    GetCursorPos(pos.as_mut_ptr());
    let hover = WindowFromPoint(core::mem::transmute::<[i32; 2], i64>(pos)) == WINDOW;
    let visible = IsWindowVisible(WINDOW) != 0;
    let covered = (0..COUNT).any(|i| SCREENS[i].rect[..2] == [0, 0] && SCREENS[i].covered);
    if covered || !(m.playing || m.held) || m.title[0] == 0 {
        if visible {
            ShowWindow(WINDOW, 0);
        }
        HOVER = false;
        return;
    }
    if hover != HOVER || !visible {
        HOVER = hover;
        let height = if hover { OPEN } else { HEADER };
        let mut area = [0, 0, GetSystemMetrics(0), GetSystemMetrics(1)];
        SystemParametersInfoA(48, 0, area.as_mut_ptr(), 0);
        let region = CreateRoundRectRgn(0, 0, WIDTH + 1, height + 1, 22, 22);
        if SetWindowRgn(WINDOW, region, 0) == 0 {
            DeleteObject(region);
        }
        SetWindowPos(
            WINDOW,
            1,
            area[2] - WIDTH - 20,
            area[1] + 20,
            WIDTH,
            height,
            0x50,
        );
        InvalidateRect(WINDOW, 0, 0);
    } else if poll {
        InvalidateRect(WINDOW, 0, 0);
    }
}
pub unsafe fn click(l: H) {
    let x = l as u16 as i32;
    let y = (l >> 16) as u16 as i32;
    if HOVER && y >= HEADER && y < OPEN {
        if let Some(m) = (&mut *(&raw mut MEDIA)).as_mut() {
            m.control(x / (WIDTH / 3));
        }
    }
}
unsafe fn fill(dc: H, r: [i32; 4], color: u32) {
    let brush = CreateSolidBrush(color);
    FillRect(dc, r.as_ptr(), brush);
    DeleteObject(brush);
}
unsafe fn label(dc: H, text: &[u16], mut r: [i32; 4], size: i32, color: u32, center: bool) {
    let font = CreateFontA(
        -size,
        0,
        0,
        0,
        if size == 15 { 600 } else { 400 },
        0,
        0,
        0,
        1,
        0,
        0,
        5,
        0,
        if center {
            c"Segoe UI Symbol"
        } else {
            c"Segoe UI"
        }
        .as_ptr()
        .cast(),
    );
    let old = SelectObject(dc, font);
    SetTextColor(dc, color);
    DrawTextW(
        dc,
        text.as_ptr(),
        -1,
        r.as_mut_ptr(),
        0x8824 | center as u32,
    );
    SelectObject(dc, old);
    DeleteObject(font);
}
pub unsafe fn paint() {
    let Some(m) = (&*(&raw const MEDIA)).as_ref() else {
        return;
    };
    let dc = GetDC(WINDOW);
    SetBkMode(dc, 1);
    fill(dc, [0, 0, WIDTH, OPEN], 0x32221b);
    label(dc, &[0x266b, 0], [4, 0, 48, HEADER], 25, 0xffdb94, true);
    label(
        dc,
        &m.title,
        [
            50,
            if m.artist[0] == 0 { 14 } else { 6 },
            228,
            if m.artist[0] == 0 { 42 } else { 30 },
        ],
        15,
        0xffffff,
        false,
    );
    label(dc, &m.artist, [50, 28, 228, 49], 13, 0xe1cab9, false);
    if HOVER {
        fill(dc, [0, HEADER, WIDTH, OPEN], 0x423128);
        for i in 0..3 {
            let symbol = match i {
                0 => 0x23ee,
                1 => {
                    if m.playing {
                        0x23f8
                    } else {
                        0x25b6
                    }
                }
                _ => 0x23ed,
            };
            label(
                dc,
                &[symbol, 0],
                [80 * i, HEADER, 80 * i + 80, OPEN],
                20,
                0xffe6bc,
                true,
            );
        }
    }
    ReleaseDC(WINDOW, dc);
}
