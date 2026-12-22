import {DesktopPlayer} from './player.js';
import {isOccupied, visibleWindows} from './fullscreen.js';
import GLib from 'gi://GLib';
import St from 'gi://St';
import Meta from 'gi://Meta';
import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import * as PanelMenu from 'resource:///org/gnome/shell/ui/panelMenu.js';
import * as PopupMenu from 'resource:///org/gnome/shell/ui/popupMenu.js';

const options = [
    ['Интенсивность', [40, 100, 180, 300, 500]],
    ['Скорость', [0.5, 0.75, 1, 1.5, 2]],
    ['Размер', [2, 4, 6, 8, 10]],
    ['Ветер', [-80, -35, 0, 35, 80]],
    ['Яркость', [20, 40, 60, 80, 100]],
];

export default class Snow extends Extension {
    enable() {
        const bytes = GLib.file_get_contents(this.path + '/flakes.wasm')[1];
        this.module = new WebAssembly.Module(bytes);
        this.file = GLib.get_user_config_dir() + '/snow-desk.json';
        this.playerEnabled = true;
        this.values = [2, 2, 2, 2, 3];
        if (GLib.file_test(this.file, GLib.FileTest.EXISTS)) {
            try {
                const config = JSON.parse(new TextDecoder().decode(GLib.file_get_contents(this.file)[1]));
                const v = Array.isArray(config) ? config : config.values;
                this.playerEnabled = config.playerEnabled !== false;
                if (Array.isArray(v) && v.length === 5 && v.every(i => Number.isInteger(i) && i >= 0 && i < 5))
                    this.values = v;
            } catch (e) { console.warn(e.message); }
        }
        this.button = new PanelMenu.Button(0, 'Snow Desk');
        this.button.add_child(new St.Label({text: '❄ ▾', style: 'font-size: 15px; padding-top: 3px;'}));
        Main.panel.addToStatusArea(this.uuid, this.button, 0, 'right');
        const toggle = new PopupMenu.PopupSwitchMenuItem('Снег', true);
        this.button.menu.addMenuItem(toggle);
        this.running = true;
        const supported = DesktopPlayer.supported();
        this.player = supported ? new DesktopPlayer(this.playerEnabled) : null;
        const playerToggle = new PopupMenu.PopupSwitchMenuItem('Мини-плеер', supported && this.playerEnabled);
        this.button.menu.addMenuItem(playerToggle);
        playerToggle.setSensitive(supported);
        playerToggle.connect('toggled', (_, on) => {
            if (!this.player)
                return;
            this.playerEnabled = on;
            this.player.setEnabled(on);
            this.saveSettings();
        });
        toggle.connect('toggled', (_, on) => { this.running = on; this.sync(); });
        options.forEach(([title, levels], i) => {
            const sub = new PopupMenu.PopupSubMenuMenuItem(title);
            this.button.menu.addMenuItem(sub);
            const update = () => { sub.label.text = title + '    ' + levels[this.values[i]]; };
            update();
            levels.forEach((value, j) => sub.menu.addAction(String(value), () => {
                this.values[i] = j;
                update();
                this.rebuild();
                this.saveSettings();
            }));
        });
        this.button.menu.addMenuItem(new PopupMenu.PopupSeparatorMenuItem(
            'Snow Desk ' + this.metadata['version-name']));
        this.signals = [
            [global.display, 'in-fullscreen-changed', () => this.sync()],
            [global.display, 'notify::focus-window', () => this.sync()],
            [global.workspace_manager, 'active-workspace-changed', () => this.sync()],
            [Main.layoutManager, 'monitors-changed', () => this.rebuild()],
            [Main.overview, 'showing', () => this.sync(true)],
            [Main.overview, 'hidden', () => this.sync()],
        ].map(([obj, name, cb]) => [obj, obj.connect(name, cb)]);
        this.rebuild();
        // Borderless windows may resize without a fullscreen or focus event.
        this.watch = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 200, () => {
            this.sync();
            return GLib.SOURCE_CONTINUE;
        });
    }

    saveSettings() {
        GLib.file_set_contents(this.file, JSON.stringify({
            values: this.values, playerEnabled: this.playerEnabled,
        }));
    }

    rebuild() {
        this.player?.place(null);
        for (const screen of this.screens ?? [])
            screen.layer.destroy();
        this.screens = Main.layoutManager.monitors.map(m => this.createScreen(m));
        const primary = this.screens.find(s => s.monitor.index === Main.layoutManager.primaryIndex);
        if (primary)
            this.player?.place(primary.layer, primary.monitor);
        this.sync();
    }

    createScreen(monitor) {
        const engine = new WebAssembly.Instance(this.module).exports;
        const data = new Float32Array(engine.memory.buffer, engine.init(Date.now() + monitor.index), 2000);
        const layer = new St.Widget({reactive: false, clip_to_allocation: true});
        layer.set_position(monitor.x, monitor.y);
        layer.set_size(monitor.width, monitor.height);
        const group = global.window_group;
        const bg = group.get_children().find(a => a instanceof Meta.BackgroundGroup);
        if (bg)
            group.insert_child_above(layer, bg);
        else
            group.insert_child_at_index(layer, 0);
        const snow = new St.Widget({reactive: false, width: monitor.width, height: monitor.height});
        layer.add_child(snow);
        const [count, speed, size, wind, brightness] = options.map((o, i) => o[1][this.values[i]]);
        this.speed = speed;
        this.wind = wind;
        const dots = Array.from({length: count}, (_, i) => {
            const d = data[4*i+2];
            const r = Math.max(1, Math.round(size*(0.35+0.65*d)));
            const dot = new St.Widget({width: r, height: r, reactive: false,
                opacity: Math.round(brightness*(1+1.5*d)),
                style: 'background-color: white; border-radius: 99px;'});
            snow.add_child(dot);
            return dot;
        });
        return {monitor, layer, snow, engine, data, dots};
    }

    sync(overview = Main.overview.visible) {
        const windows = visibleWindows(global);
        for (const {monitor, layer, snow} of this.screens) {
            snow.visible = this.running;
            layer.visible = !overview &&
                !isOccupied(global.display, monitor, windows, Meta.WindowType);
        }
        const active = this.running && this.screens.some(s => s.layer.visible);
        if (!active && this.timer) {
            GLib.Source.remove(this.timer);
            this.timer = 0;
        } else if (active && !this.timer) {
            let last = GLib.get_monotonic_time();
            this.timer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 33, () => {
                const now = GLib.get_monotonic_time();
                const dt = Math.min(0.1, (now-last)/1e6);
                last = now;
                for (const {layer, engine, dots, data, monitor} of this.screens) {
                    if (!layer.visible)
                        continue;
                    const {width, height} = monitor;
                    engine.step(dots.length, dt, this.speed, this.wind, width, height);
                    dots.forEach((dot, i) => dot.set_translation(
                        width*data[4*i], height*data[4*i+1], 0));
                }
                return GLib.SOURCE_CONTINUE;
            });
        }
    }

    disable() {
        this.player?.destroy();
        this.player = null;
        GLib.Source.remove(this.watch);
        for (const [obj, id] of this.signals)
            obj.disconnect(id);
        if (this.timer)
            GLib.Source.remove(this.timer);
        this.timer = 0;
        for (const screen of this.screens)
            screen.layer.destroy();
        this.button.destroy();
        this.screens = this.button = this.module = this.signals = null;
    }
}
