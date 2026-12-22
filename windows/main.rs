#![no_std]
#![no_main]
#![windows_subsystem = "windows"]
#[path = "../src/lib.rs"]
mod flakes;
mod media;
mod player;
mod visibility;
#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn ExitProcess(code: u32) -> !;
}
type H = isize;
type S = *const u8;
#[repr(C)]
struct Class {
    style: u32,
    proc: unsafe extern "system" fn(H, u32, H, H) -> H,
    extra: [i32; 2],
    instance: H,
    icon: H,
    cursor: H,
    brush: H,
    menu: H,
    name: S,
}
#[repr(C)]
struct Tray {
    size: u32,
    hwnd: H,
    id: u32,
    flags: u32,
    msg: u32,
    icon: H,
    tip: [u16; 128],
    rest: [u8; 680],
}
#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn GetModuleHandleA(s: H) -> H;
    fn GetTickCount() -> u32;
}
#[link(name = "shell32", kind = "raw-dylib")]
extern "system" {
    fn Shell_NotifyIconW(cmd: u32, data: *const Tray) -> i32;
}
#[link(name = "user32", kind = "raw-dylib")]
extern "system" {
    fn RegisterClassA(c: *const Class) -> u16;
    fn FindWindowA(c: S, t: H) -> H;
    fn CreateWindowExA(
        ex: u32,
        c: S,
        t: S,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: H,
        m: H,
        instance: H,
        p: H,
    ) -> H;
    fn LoadCursorA(h: H, id: H) -> H;
    fn CreateIcon(
        instance: H,
        width: i32,
        height: i32,
        planes: u8,
        bpp: u8,
        mask: *const u8,
        color: *const u8,
    ) -> H;
    fn DestroyIcon(icon: H) -> i32;
    fn LoadIconA(h: H, id: H) -> H;
    fn IsZoomed(h: H) -> i32;
    fn MonitorFromWindow(h: H, flags: u32) -> H;
    fn GetWindowLongW(h: H, index: i32) -> i32;
    fn GetSystemMetrics(i: i32) -> i32;
    fn SetWindowPos(hwnd: H, after: H, x: i32, y: i32, w: i32, h: i32, flags: u32) -> i32;
    fn ShowWindow(hwnd: H, cmd: i32) -> i32;
    fn GetClassNameA(h: H, name: *mut u8, len: i32) -> i32;
    fn EnumDisplayMonitors(
        dc: H,
        clip: H,
        callback: unsafe extern "system" fn(H, H, *const [i32; 4], H) -> i32,
        data: H,
    ) -> i32;
    fn EnumWindows(callback: unsafe extern "system" fn(H, H) -> i32, data: H) -> i32;
    fn IsWindowVisible(h: H) -> i32;
    fn GetShellWindow() -> H;
    fn GetWindowRect(hwnd: H, r: *mut i32) -> i32;
    fn IsIconic(hwnd: H) -> i32;
    fn SetForegroundWindow(hwnd: H) -> i32;
    fn GetMessageA(m: *mut H, h: H, a: u32, b: u32) -> i32;
    fn DispatchMessageA(m: *const H) -> H;
    fn DefWindowProcA(h: H, m: u32, w: H, l: H) -> H;
    fn KillTimer(h: H, id: usize) -> i32;
    fn SetTimer(h: H, id: usize, ms: u32, cb: H) -> usize;
    fn CreatePopupMenu() -> H;
    fn AppendMenuA(menu: H, flags: u32, id: H, label: S) -> i32;
    fn TrackPopupMenu(menu: H, flags: u32, x: i32, y: i32, r: i32, h: H, p: H) -> i32;
    fn DestroyMenu(m: H) -> i32;
    fn UpdateLayeredWindow(
        hwnd: H,
        dst: H,
        pos: *const i32,
        size: *const i32,
        src: H,
        origin: *const i32,
        key: u32,
        blend: *const u8,
        flags: u32,
    ) -> i32;
    fn GetDC(h: H) -> H;
    fn ReleaseDC(h: H, dc: H) -> i32;
    fn GetCursorPos(pos: *mut i32) -> i32;
    fn PostMessageA(h: H, m: u32, w: H, l: H) -> i32;
    fn RegisterWindowMessageA(s: S) -> u32;
}
#[link(name = "gdi32", kind = "raw-dylib")]
extern "system" {
    fn CreateCompatibleDC(dc: H) -> H;
    fn CreateDIBSection(
        dc: H,
        info: *const i32,
        usage: u32,
        bits: *mut *mut u32,
        section: H,
        offset: u32,
    ) -> H;
    fn SelectObject(dc: H, obj: H) -> H;
    fn SetTextColor(dc: H, c: u32) -> u32;
    fn SetBkMode(dc: H, m: i32) -> i32;
}
#[link(name = "advapi32", kind = "raw-dylib")]
extern "system" {
    fn RegSetKeyValueA(key: H, path: S, name: S, kind: u32, data: *const u8, n: u32) -> i32;
    fn RegGetValueA(
        key: H,
        path: S,
        name: S,
        flags: u32,
        kind: H,
        data: *mut u8,
        n: *mut u32,
    ) -> i32;
}
#[no_mangle]
static _fltused: i32 = 0;
const CLASS: S = c"SnowDeskRust".as_ptr().cast();
const KEY: H = 0x80000001u32 as i32 as H;
const PATH: S = c"Software\\SnowDesk".as_ptr().cast();
const VALUE: S = c"Settings".as_ptr().cast();
static mut SETTINGS: [u8; 5] = [2, 2, 2, 2, 3];
#[link(name = "shcore", kind = "raw-dylib")]
extern "system" {
    fn SetProcessDpiAwareness(mode: i32) -> i32;
}
#[link(name = "dwmapi", kind = "raw-dylib")]
extern "system" {
    fn DwmGetWindowAttribute(h: H, attr: u32, value: *mut u32, size: u32) -> i32;
}
#[derive(Clone, Copy)]
struct Screen {
    monitor: H,
    rect: [i32; 4],
    hwnd: H,
    dc: H,
    bits: *mut u32,
    covered: bool,
    visible: bool,
    points: [flakes::Flake; flakes::MAX],
}
static mut SCREENS: [Screen; 16] = [Screen {
    monitor: 0,
    rect: [0; 4],
    hwnd: 0,
    dc: 0,
    bits: core::ptr::null_mut(),
    covered: false,
    visible: false,
    points: flakes::EMPTY,
}; 16];
static mut COUNT: usize = 0;
static mut BUTTON: H = 0;

static mut PAUSED: bool = false;
static mut SCAN: u32 = 0;
static mut TASKBAR: u32 = 0;
static mut LAST: u32 = 0;

unsafe fn tray(cmd: u32) {
    // NOTIFYICONDATAW (x64). Only the header and tooltip are used.
    let mut t: Tray = core::mem::zeroed();
    t.size = core::mem::size_of::<Tray>() as u32;
    t.hwnd = BUTTON;
    t.id = 1;
    t.flags = 7;
    t.msg = 0x8001;
    // High-contrast snowflake on a blue disc.
    let mut pixels = [0u32; 256];
    let mut mask = [0xffu8; 32];
    for y in 0i32..16 {
        for x in 0i32..16 {
            let (a, b) = ((2 * x - 15).abs(), (2 * y - 15).abs());
            if a * a + b * b > 240 {
                continue;
            }
            let i = (y * 16 + x) as usize;
            mask[i / 8] &= !(128 >> (i % 8));
            pixels[i] = if (a == 1 || b == 1 || (a == b && a <= 9)) && a + b < 21 {
                0xffffffff
            } else {
                0xff1477af
            };
        }
    }
    let icon = CreateIcon(
        GetModuleHandleA(0),
        16,
        16,
        1,
        32,
        mask.as_ptr(),
        pixels.as_ptr().cast(),
    );
    t.icon = if icon == 0 { LoadIconA(0, 32512) } else { icon };
    for (i, c) in "Snow Desk".encode_utf16().enumerate() {
        t.tip[i] = c;
    }
    let ok = Shell_NotifyIconW(cmd, &t);
    if icon != 0 {
        DestroyIcon(icon);
    }
    if cmd == 0 {
        if ok == 0 {
            SetTimer(BUTTON, 3, 2000, 0);
        } else {
            KillTimer(BUTTON, 3);
        }
    }
}
unsafe fn menu() {
    let root = CreatePopupMenu();
    let names = [c"Intensity", c"Speed", c"Size", c"Wind", c"Brightness"];
    let choices = [
        [c"40", c"100", c"180", c"300", c"500"],
        [c"0.5x", c"0.75x", c"1x", c"1.5x", c"2x"],
        [c"2 px", c"4 px", c"6 px", c"8 px", c"10 px"],
        [c"-80", c"-35", c"0", c"+35", c"+80"],
        [c"20%", c"40%", c"60%", c"80%", c"100%"],
    ];
    AppendMenuA(
        root,
        0,
        1,
        if PAUSED { c"Resume" } else { c"Pause" }.as_ptr().cast(),
    );
    AppendMenuA(
        root,
        player::menu_flags(),
        3,
        c"Mini player".as_ptr().cast(),
    );
    for i in 0..5 {
        let sub = CreatePopupMenu();
        for j in 0..5 {
            AppendMenuA(
                sub,
                if SETTINGS[i] == j as u8 { 8 } else { 0 },
                (10 + i * 5 + j) as H,
                choices[i][j].as_ptr().cast(),
            );
        }
        AppendMenuA(root, 16, sub, names[i].as_ptr().cast());
    }
    AppendMenuA(root, 0, 2, c"Exit".as_ptr().cast());
    SetForegroundWindow(BUTTON);
    let mut pos = [0; 2];
    GetCursorPos(pos.as_mut_ptr());
    let cmd = TrackPopupMenu(root, 0x102, pos[0], pos[1], 0, BUTTON, 0);
    PostMessageA(BUTTON, 0, 0, 0);
    DestroyMenu(root);
    match cmd {
        1 => PAUSED = !PAUSED,
        3 => player::toggle(),
        2 => {
            tray(2);
            ExitProcess(0)
        }
        10..=34 => {
            SETTINGS[((cmd - 10) / 5) as usize] = (cmd % 5) as u8;
            RegSetKeyValueA(KEY, PATH, VALUE, 3, (&raw const SETTINGS).cast(), 5);
        }
        _ => (),
    }

    for i in 0..COUNT {
        SetWindowPos(SCREENS[i].hwnd, 1, 0, 0, 0, 0, 0x13);
    }
    SCAN = 0;
}

unsafe extern "system" fn add_screen(monitor: H, _: H, rect: *const [i32; 4], instance: H) -> i32 {
    if COUNT >= 16 {
        return 0;
    }
    let [x, y, right, bottom] = *rect;
    let (width, height) = (right - x, bottom - y);
    if width <= 0 || height <= 0 {
        return 1;
    }
    let dc = CreateCompatibleDC(0);
    let mut bits = core::ptr::null_mut();
    let info = [40, width, -height, 0x200001, 0, 0, 0, 0, 0, 0];
    let bitmap = CreateDIBSection(dc, info.as_ptr(), 0, &mut bits, 0, 0);
    if bitmap == 0 || dc == 0 {
        ExitProcess(2)
    }
    SelectObject(dc, bitmap);
    let hwnd = CreateWindowExA(
        0x080800a0,
        CLASS,
        c"Snow Desk".as_ptr().cast(),
        0x80000000,
        x,
        y,
        width,
        height,
        0,
        0,
        instance,
        0,
    );
    if hwnd == 0 {
        ExitProcess(3)
    }
    let screen = &mut SCREENS[COUNT];
    screen.monitor = monitor;
    screen.rect = *rect;
    screen.hwnd = hwnd;
    screen.dc = dc;
    screen.bits = bits;
    let seed = GetTickCount().wrapping_add(COUNT as u32);
    screen
        .points
        .as_mut_ptr()
        .copy_from_nonoverlapping(flakes::init(seed), flakes::MAX);
    COUNT += 1;
    1
}

// Skip desktop surfaces, hidden virtual desktops and our own overlays.
unsafe extern "system" fn inspect_window(h: H, _: H) -> i32 {
    if h == BUTTON
        || h == player::WINDOW
        || h == GetShellWindow()
        || IsWindowVisible(h) == 0
        || IsIconic(h) != 0
        || (0..COUNT).any(|i| SCREENS[i].hwnd == h)
    {
        return 1;
    }
    // Ignore transient tool windows, non-activating overlays and pop-up menus.
    let ex = GetWindowLongW(h, -20);
    if ex & 0x00040000 == 0 && ex & 0x08000080 != 0 {
        return 1;
    }
    // DWMWA_EXTENDED_FRAME_BOUNDS excludes the transparent resize margins.
    let mut r = [0i32; 4];
    if DwmGetWindowAttribute(h, 9, r.as_mut_ptr().cast(), 16) < 0
        && GetWindowRect(h, r.as_mut_ptr()) == 0
    {
        return 1;
    }
    let mut name = [0u8; 32];
    let len = GetClassNameA(h, name.as_mut_ptr(), 32);
    if matches!(
        &name[..len as usize],
        b"WorkerW"
            | b"Progman"
            | b"Shell_TrayWnd"
            | b"Shell_SecondaryTrayWnd"
            | b"#32768"
            | b"tooltips_class32"
    ) {
        return 1;
    }
    let mut cloaked = 0;
    if DwmGetWindowAttribute(h, 14, &mut cloaked, 4) == 0 && cloaked != 0 {
        return 1;
    }
    let zoomed = (IsZoomed(h) != 0).then(|| MonitorFromWindow(h, 2));
    for i in 0..COUNT {
        if visibility::occupies(
            r,
            SCREENS[i].rect,
            zoomed.map(|id| id == SCREENS[i].monitor),
        ) {
            SCREENS[i].covered = true;
        }
    }
    1
}
unsafe fn frame() {
    let now = GetTickCount();
    if SCAN == 0 || now.wrapping_sub(SCAN) >= 180 {
        SCAN = now;
        for i in 0..COUNT {
            SCREENS[i].covered = false;
        }
        if EnumWindows(inspect_window, 0) == 0 {
            for i in 0..COUNT {
                SCREENS[i].covered = true;
            }
        }
        if player::WINDOW != 0
            && (0..COUNT).any(|i| SCREENS[i].rect[..2] == [0, 0] && SCREENS[i].covered)
            && IsWindowVisible(player::WINDOW) != 0
        {
            ShowWindow(player::WINDOW, 0);
        }
        let mut active = false;
        for i in 0..COUNT {
            let show = !PAUSED && !SCREENS[i].covered;
            active |= show;
            if SCREENS[i].visible != show {
                SCREENS[i].visible = show;
                SetWindowPos(
                    SCREENS[i].hwnd,
                    1,
                    0,
                    0,
                    0,
                    0,
                    if show { 0x53 } else { 0x93 },
                );
            }
        }
        SetTimer(BUTTON, 1, if active { 33 } else { 200 }, 0);
    }
    let dt = now.wrapping_sub(LAST).min(100) as f32 / 1000.;
    LAST = now;
    for i in 0..COUNT {
        if SCREENS[i].visible {
            draw(&mut SCREENS[i], dt);
        }
    }
}
unsafe fn draw(screen: &mut Screen, dt: f32) {
    let [x0, y0, right, bottom] = screen.rect;
    let (width, height) = (right - x0, bottom - y0);
    let [a, b, c, d, e] = SETTINGS.map(usize::from);
    let count = [40, 100, 180, 300, 500][a];
    flakes::advance(
        &mut screen.points[..count],
        dt,
        [0.5, 0.75, 1., 1.5, 2.][b],
        [-80., -35., 0., 35., 80.][d],
        width as f32,
        height as f32,
    );
    // Top-down premultiplied BGRA, transparent outside the flakes.
    screen.bits.write_bytes(0, (width * height) as usize);
    for i in 0..count {
        let f = screen.points[i];
        let x = (f.x * width as f32) as i32;
        let y = (f.y * height as f32) as i32;
        let radius = (c + 1) as f32 * (0.35 + 0.65 * f.depth);
        let r = radius as i32;
        for j in -r..=r {
            for k in -r..=r {
                if (x + k) as u32 >= width as u32 || (y + j) as u32 >= height as u32 {
                    continue;
                }
                let alpha = (radius * radius + 0.5 - (j * j + k * k) as f32).clamp(0., 1.)
                    * (e + 1) as f32
                    * (20. + 30. * f.depth);
                *screen.bits.add(((y + j) * width + x + k) as usize) = alpha as u32 * 0x01010101;
            }
        }
    }
    UpdateLayeredWindow(
        screen.hwnd,
        0,
        [x0, y0].as_ptr(),
        [width, height].as_ptr(),
        screen.dc,
        [0, 0].as_ptr(),
        0,
        [0, 0, 255, 1].as_ptr(),
        2,
    );
}
unsafe extern "system" fn procedure(h: H, m: u32, w: H, l: H) -> H {
    if TASKBAR != 0 && m == TASKBAR && h == BUTTON {
        tray(0);
        return 0;
    }
    match m {
        0x113 if h == BUTTON && w == 1 => frame(),
        0x113 if h == BUTTON && w == 3 => {
            KillTimer(BUTTON, 3);
            tray(0);
        }
        0x113 if h == BUTTON && w == 2 => player::tick(),
        0x8001 if h == BUTTON && (l == 0x202 || l == 0x205) => menu(),
        0x202 if h == player::WINDOW => player::click(l),
        15 if h == player::WINDOW => {
            DefWindowProcA(h, m, w, l);
            player::paint();
        }
        16 => {
            tray(2);
            ExitProcess(0)
        }
        _ => return DefWindowProcA(h, m, w, l),
    }
    0
}
#[no_mangle]
pub unsafe extern "system" fn start() -> ! {
    if FindWindowA(CLASS, 0) != 0 {
        ExitProcess(0)
    }
    SetProcessDpiAwareness(2);

    let instance = GetModuleHandleA(0);
    let cl = Class {
        style: 0,
        proc: procedure,
        extra: [0; 2],
        instance,
        icon: 0,
        cursor: LoadCursorA(0, 32512),
        brush: 0,
        menu: 0,
        name: CLASS,
    };
    if RegisterClassA(&cl) == 0 {
        ExitProcess(1)
    }
    let mut v = [0u8; 5];
    let mut len = 5;
    if RegGetValueA(KEY, PATH, VALUE, 8, 0, v.as_mut_ptr(), &mut len) == 0
        && len == 5
        && v.iter().all(|i| *i < 5)
    {
        SETTINGS = v;
    }
    EnumDisplayMonitors(0, 0, add_screen, instance);
    BUTTON = CreateWindowExA(
        0x08000080,
        CLASS,
        c"Snow settings".as_ptr().cast(),
        0x80000000,
        0,
        0,
        0,
        0,
        0,
        0,
        instance,
        0,
    );
    if COUNT == 0 || BUTTON == 0 {
        ExitProcess(3)
    }
    TASKBAR = RegisterWindowMessageA(c"TaskbarCreated".as_ptr().cast());
    tray(0);
    player::init(instance);
    frame();
    let mut msg = [0isize; 8];
    while GetMessageA(msg.as_mut_ptr(), 0, 0, 0) > 0 {
        DispatchMessageA(msg.as_ptr());
    }
    ExitProcess(0)
}
