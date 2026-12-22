// Win32 RECTs use exclusive right and bottom edges.
pub fn occupies(frame: [i32; 4], monitor: [i32; 4], maximized_on: Option<bool>) -> bool {
    let [x, y, right, bottom] = frame;
    let [left, top, end, lower] = monitor;
    if right <= x || bottom <= y {
        return false;
    }
    // Maximized windows can have invisible resize borders on adjacent displays.
    if let Some(local) = maximized_on {
        return local || (x <= left && y <= top && right >= end && bottom >= lower);
    }
    x < end && y < lower && right > left && bottom > top
}

#[cfg(test)]
mod tests {
    use super::occupies;
    const MAIN: [i32; 4] = [0, 0, 1920, 1080];
    const LEFT: [i32; 4] = [-1280, 120, 0, 840];

    #[test]
    fn windows_are_independent() {
        let apps = [[50, 80, 600, 450], [-900, 200, -50, 720]];
        for monitor in [MAIN, LEFT] {
            assert!(apps.iter().any(|r| occupies(*r, monitor, None)));
        }
        assert!(!occupies(apps[0], LEFT, None));
        assert!(!occupies(apps[1], MAIN, None));
        assert!(!occupies(LEFT, MAIN, None));
        assert!(!occupies([90, 90, 90, 90], MAIN, None));
    }

    #[test]
    fn borders_and_spanning_windows() {
        let maximized = [-8, -8, 1928, 1040];
        assert!(occupies(maximized, MAIN, Some(true)));
        assert!(!occupies(maximized, LEFT, Some(false)));
        for monitor in [MAIN, LEFT] {
            assert!(occupies([-250, 200, 500, 700], monitor, None));
        }
    }
}
