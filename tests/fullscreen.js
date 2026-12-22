import {isOccupied, visibleWindows} from '../linux/fullscreen.js';

const types = {NORMAL: 0, DESKTOP: 1, DOCK: 2, DIALOG: 3};
const main = {index: 0, x: 0, y: 0, width: 1920, height: 1080};
const left = {index: 1, x: -1280, y: 120, width: 1280, height: 720};
const display = {get_focus_window: () => null, get_monitor_in_fullscreen: () => false};
const win = {
    get_window_type: () => types.NORMAL,
    showing_on_its_workspace: () => true,
    located_on_workspace: () => true,
    get_monitor: () => 0,
    is_fullscreen: () => false,
    is_maximized: () => false,
    get_frame_rect: () => main,
};
function check(name, expected, ...windows) {
    const visible = visibleWindows({display, get_window_actors: () => [],
        workspace_manager: {get_active_workspace: () => ({list_windows: () => windows})}});
    const actual = [main, left].filter(m => isOccupied(display, m, visible, types))
        .map(m => m.index).join(',');
    if (actual !== expected)
        throw new Error(name);
    print('OK ' + name);
}
check('empty workspace', '');
check('borderless', '0', win);
check('second monitor', '1', {...win, get_frame_rect: () => left});
check('panel visible', '0', {...win, get_frame_rect: () => ({...main, y: 32, height: 1048})});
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
const app = {...win, get_frame_rect: () => ({x: 40, y: 80, width: 650, height: 400})};
const other = {...win, get_monitor: () => 1,
    get_frame_rect: () => ({x: -980, y: 200, width: 800, height: 480})};
check('two windowed apps', '0,1', app, other);
check('only left occupied', '1', {...app, minimized: true}, other);
check('only primary occupied', '0', app, {...other, minimized: true});
check('shared edge', '1', {...other, get_frame_rect: () => ({...left, width: 1280})});
check('straddling both', '0,1', {...app, get_frame_rect: () => ({x: -100, y: 200, width: 300, height: 300})});
check('maximized border', '0', {...win, is_maximized: () => true,
    get_frame_rect: () => ({...main, x: -8, width: 1936})});
check('zero size', '', {...win, get_frame_rect: () => ({...main, width: 0})});
display.get_monitor_in_fullscreen = index => index === 1;
check('Mutter fullscreen', '1');

// Exercise the extension's shared player/snow layer with a simulated workspace.
import GLib from 'gi://GLib';
const source = new TextDecoder().decode(GLib.file_get_contents('linux/extension.js')[1]);
let listed = [];
display.get_monitor_in_fullscreen = () => false;
const shell = {display, get_window_actors: () => [], workspace_manager: {
    get_active_workspace: () => ({list_windows: () => listed}),
}};
const Extension = new Function('GLib', 'global', 'Meta', 'isOccupied', 'visibleWindows',
    source.replace(/^import .*$/gm, '').replace('export default class Snow extends Extension', 'return class Snow'))(
    GLib, shell, {WindowType: types}, isOccupied, visibleWindows);
const extension = new Extension();
extension.running = true;
extension.screens = [main, left].map(monitor => ({monitor, layer: {}, snow: {}}));
function verifyLayers(primary, secondary, ...apps) {
    listed = apps;
    extension.sync(false);
    if (extension.screens[0].layer.visible !== primary ||
        extension.screens[1].layer.visible !== secondary ||
        Boolean(extension.timer) !== (primary || secondary))
        throw Error('Incorrect layer or timer state');
}
verifyLayers(true, true);
verifyLayers(false, true, app);
verifyLayers(false, false, app, other);
verifyLayers(true, false, other);
verifyLayers(false, false, app, other);
print('OK shared layer visibility and animation timer');

// Simulate a focused Electron window missing from the workspace list and a
// GTK terminal mapped on a secondary display during a workspace transition.
const code = {...app, get_wm_class: () => 'Code'};
const terminal = {...other, get_wm_class: () => 'org.gnome.Console',
    showing_on_its_workspace: () => false};
const actor = win => ({mapped: true, visible: true, get_meta_window: () => win});
display.get_focus_window = () => code;
shell.get_window_actors = () => [actor(terminal)];
verifyLayers(false, false);
display.get_focus_window = () => null;
verifyLayers(true, false);
shell.get_window_actors = () => [actor(code), actor({...terminal, minimized: true})];
verifyLayers(false, true);
shell.get_window_actors = () => [actor({...code, located_on_workspace: () => false}),
    {...actor(terminal), mapped: false}];
verifyLayers(true, true);
verifyLayers(false, false, app, other);
print('OK simulated Code and Console, focused, minimized and off-workspace windows');
