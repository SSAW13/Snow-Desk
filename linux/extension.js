import {hasFullscreen} from './fullscreen.js';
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
        this.engine = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports;
        this.data = new Float32Array(this.engine.memory.buffer, this.engine.init(Date.now()), 2000);
        this.file = GLib.get_user_config_dir() + '/snow-desk.json';
        this.values = [2, 2, 2, 2, 3];
        if (GLib.file_test(this.file, GLib.FileTest.EXISTS)) {
            try {
                const v = JSON.parse(new TextDecoder().decode(GLib.file_get_contents(this.file)[1]));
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
                GLib.file_set_contents(this.file, JSON.stringify(this.values));
            }));
        });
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
        this.watch = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 500, () => {
            this.sync();
            return GLib.SOURCE_CONTINUE;
        });
    }

    rebuild() {
        this.layer?.destroy();
        this.layer = new St.Widget({reactive: false, clip_to_allocation: true});
        this.layer.set_size(global.stage.width, global.stage.height);
        const group = global.window_group;
        const bg = group.get_children().find(a => a instanceof Meta.BackgroundGroup);
        if (bg)
            group.insert_child_above(this.layer, bg);
        else
            group.insert_child_at_index(this.layer, 0);
        const [count, speed, size, wind, brightness] = options.map((o, i) => o[1][this.values[i]]);
        this.speed = speed;
        this.wind = wind;
        this.dots = Array.from({length: count}, (_, i) => {
            const d = this.data[4*i+2];
            const r = Math.max(1, Math.round(size*(0.35+0.65*d)));
            const dot = new St.Widget({width: r, height: r, reactive: false,
                opacity: Math.round(brightness*(1+1.5*d)),
                style: 'background-color: white; border-radius: 99px;'});
            this.layer.add_child(dot);
            return dot;
        });
        this.sync();
    }

    sync(overview = Main.overview.visible) {
        const active = this.running && !overview &&
            !hasFullscreen(global.display, Main.layoutManager.monitors,
                global.workspace_manager.get_active_workspace(), Meta.WindowType);
        this.layer.visible = active;
        if (!active && this.timer) {
            GLib.Source.remove(this.timer);
            this.timer = 0;
        } else if (active && !this.timer) {
            let last = GLib.get_monotonic_time();
            this.timer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 33, () => {
                const now = GLib.get_monotonic_time();
                const {width, height} = this.layer;
                this.engine.step(this.dots.length, Math.min(0.1, (now-last)/1e6), this.speed, this.wind, width, height);
                last = now;
                this.dots.forEach((dot, i) => dot.set_translation(
                    width*this.data[4*i], height*this.data[4*i+1], 0));
                return GLib.SOURCE_CONTINUE;
            });
        }
    }

    disable() {
        GLib.Source.remove(this.watch);
        for (const [obj, id] of this.signals)
            obj.disconnect(id);
        if (this.timer)
            GLib.Source.remove(this.timer);
        this.timer = 0;
        this.layer.destroy();
        this.button.destroy();
        this.layer = this.button = this.engine = this.data = this.dots = this.signals = null;
    }
}
