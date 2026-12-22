#![cfg_attr(target_arch = "wasm32", no_std)]
#[cfg(all(not(test), any(windows, target_arch = "wasm32")))]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {
        core::hint::spin_loop()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flake {
    pub x: f32,
    pub y: f32,
    pub depth: f32,
    phase: f32,
}
pub const MAX: usize = 500;
pub const EMPTY: [Flake; MAX] = [Flake {
    x: 0.,
    y: 0.,
    depth: 0.,
    phase: 0.,
}; MAX];
static mut FIELD: [Flake; MAX] = EMPTY;

fn random(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    (*seed >> 8) as f32 / 16777216.
}
/// Single-threaded rendering. Coordinates are normalized to the desktop.
#[no_mangle]
pub unsafe extern "C" fn init(mut seed: u32) -> *const Flake {
    let p = core::ptr::addr_of_mut!(FIELD).cast::<Flake>();
    for i in 0..MAX {
        p.add(i).write(Flake {
            x: random(&mut seed),
            y: random(&mut seed),
            depth: random(&mut seed),
            phase: random(&mut seed),
        });
    }
    p
}
fn wrap(x: f32) -> f32 {
    if x >= 1. {
        x - 1.
    } else if x < 0. {
        x + 1.
    } else {
        x
    }
}
#[no_mangle]
pub unsafe extern "C" fn step(n: usize, dt: f32, speed: f32, wind: f32, w: f32, h: f32) {
    advance(
        &mut (&mut *(&raw mut FIELD))[..n.min(MAX)],
        dt,
        speed,
        wind,
        w,
        h,
    );
}
pub fn advance(points: &mut [Flake], dt: f32, speed: f32, wind: f32, w: f32, h: f32) {
    for f in points {
        f.phase = wrap(f.phase + dt * (0.1 + 0.15 * f.depth));
        let wave = 1. - 4. * (f.phase - 0.5).abs();
        f.x = wrap(f.x + dt * (wind + wave * 22.) * (0.5 + f.depth) / w);
        f.y = wrap(f.y + dt * speed * (24. + 60. * f.depth) / h);
    }
}
#[test]
fn bounds_and_pause() {
    unsafe {
        let p = init(123);
        let y = (*p).y;
        step(500, 0., 1., 0., 1920., 1080.);
        assert_eq!(y, (*p).y);
        for _ in 0..5000 {
            step(500, 0.04, 2., -80., 800., 600.);
        }
        assert_ne!(y, (*p).y);
        for i in 0..500 {
            let f = *p.add(i);
            assert!((0.0..1.0).contains(&f.x) && (0.0..1.0).contains(&f.y));
        }
    }
}
