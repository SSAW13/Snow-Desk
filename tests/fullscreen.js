import {hasFullscreen} from '../linux/fullscreen.js';

const types = {NORMAL: 0, DESKTOP: 1, DOCK: 2, DIALOG: 3};
const main = {index: 0, x: 0, y: 0, width: 1920, height: 1080};
const left = {index: 1, x: -1280, y: 120, width: 1280, height: 720};
const display = {get_monitor_in_fullscreen: () => false};
const win = {
    get_window_type: () => types.NORMAL,
    showing_on_its_workspace: () => true,
    is_fullscreen: () => false,
    get_frame_rect: () => main,
};
function check(name, expected, ...windows) {
    const actual = hasFullscreen(display, [main, left], {list_windows: () => windows}, types);
    if (actual !== expected)
        throw new Error(name);
    print('OK ' + name);
}
check('empty workspace', false);
check('borderless', true, win);
check('second monitor', true, {...win, get_frame_rect: () => left});
check('panel visible', false, {...win, get_frame_rect: () => ({...main, y: 32, height: 1048})});
check('minimized', false, {...win, minimized: true});
check('hidden', false, {...win, showing_on_its_workspace: () => false});
check('desktop and dock', false, ...[1, 2].map(type => ({...win, get_window_type: () => type})));
check('native fullscreen behind dialog', true, {...win, get_window_type: () => types.DIALOG,
    get_frame_rect: () => ({...main, width: 400})}, {...win, is_fullscreen: () => true,
    get_frame_rect: () => ({...main, width: 1500})});
display.get_monitor_in_fullscreen = index => index === 1;
check('Mutter fullscreen', true);
