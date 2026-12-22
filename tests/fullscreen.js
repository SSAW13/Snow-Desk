import {hasFullscreen} from '../linux/fullscreen.js';

const types = {NORMAL: 0, DESKTOP: 1, DOCK: 2, DIALOG: 3};
const main = {index: 0, x: 0, y: 0, width: 1920, height: 1080};
const left = {index: 1, x: -1280, y: 120, width: 1280, height: 720};
const display = {get_monitor_in_fullscreen: () => false};
const win = {
    get_window_type: () => types.NORMAL,
    showing_on_its_workspace: () => true,
    get_monitor: () => 0,
    is_fullscreen: () => false,
    get_frame_rect: () => main,
};
function check(name, expected, ...windows) {
    const actual = [main, left].filter(m => hasFullscreen(display, m, windows, types))
        .map(m => m.index).join(',');
    if (actual !== expected)
        throw new Error(name);
    print('OK ' + name);
}
check('empty workspace', '');
check('borderless', '0', win);
check('second monitor', '1', {...win, get_frame_rect: () => left});
check('panel visible', '', {...win, get_frame_rect: () => ({...main, y: 32, height: 1048})});
check('minimized', '', {...win, minimized: true});
check('hidden', '', {...win, showing_on_its_workspace: () => false});
check('desktop and dock', '', ...[1, 2].map(type => ({...win, get_window_type: () => type})));
check('native fullscreen behind dialog', '0', {...win, get_window_type: () => types.DIALOG,
    get_frame_rect: () => ({...main, width: 400})}, {...win, is_fullscreen: () => true,
    get_frame_rect: () => ({...main, width: 1500})});
check('both occupied', '0,1', win, {...win, get_frame_rect: () => left});
check('one spanning window', '0,1', {...win, get_frame_rect: () => ({...main, x: -1280, width: 3200})});
check('native on left', '1', {...win, is_fullscreen: () => true, get_monitor: () => 1,
    get_frame_rect: () => ({...left, width: 1200})});
display.get_monitor_in_fullscreen = index => index === 1;
check('Mutter fullscreen', '1');
