import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import St from 'gi://St';
import Clutter from 'gi://Clutter';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';

const path = '/org/mpris/MediaPlayer2';
const iface = 'org.mpris.MediaPlayer2.Player';

export class DesktopPlayer {
    static supported() {
        try {
            return !!Gio.DBus.session && !Gio.DBus.session.is_closed();
        } catch {
            return false;
        }
    }

    constructor(enabled = true) {
        this.cancel = new Gio.Cancellable();
        this.card = new St.BoxLayout({
            orientation: Clutter.Orientation.VERTICAL, reactive: true, track_hover: true,
            visible: false, width: 240,
            style: 'background-color: rgba(27,34,50,0.94); color: white; border-radius: 14px; padding: 10px 14px;',
        });
        const row = new St.BoxLayout({style: 'spacing: 12px;'});
        row.add_child(new St.Icon({icon_name: 'audio-x-generic-symbolic', icon_size: 24,
            style: 'color: #94dbff;', y_align: Clutter.ActorAlign.CENTER}));
        const text = new St.BoxLayout({orientation: Clutter.Orientation.VERTICAL, x_expand: true});
        this.title = new St.Label({style: 'font-size: 15px; font-weight: bold;'});
        this.artist = new St.Label({style: 'font-size: 13px; color: #b9cae1;'});
        text.add_child(this.title);
        text.add_child(this.artist);
        row.add_child(text);
        this.card.add_child(row);
        this.controls = new St.BoxLayout({visible: false, style: 'padding-top: 8px;'});
        for (const [command, icon, name] of [
            ['Previous', 'skip-backward', 'Предыдущий трек'],
            ['PlayPause', 'pause', 'Пауза'],
            ['Next', 'skip-forward', 'Следующий трек'],
        ]) {
            const glyph = new St.Icon({icon_name: 'media-' + icon + '-symbolic', icon_size: 20});
            const button = new St.Button({child: glyph, x_expand: true, accessible_name: name,
                style_class: 'snow-control', style: 'padding: 7px; color: #bce6ff;'});
            if (command === 'PlayPause') {
                this.toggle = glyph;
                this.toggleButton = button;
            }
            button.connect('clicked', () => this.command(command));
            this.controls.add_child(button);
        }
        this.card.add_child(this.controls);
        this.card.connect('notify::hover', () => {
            this.controls.visible = this.card.hover;
        });
        this.setEnabled(enabled);
    }

    setEnabled(enabled) {
        if (this.enabled === enabled)
            return;
        this.enabled = enabled;
        if (!enabled) {
            if (this.watch)
                GLib.Source.remove(this.watch);
            this.watch = 0;
            this.card.hide();
            return;
        }
        this.watch = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 800, () => {
            this.refresh();
            return GLib.SOURCE_CONTINUE;
        });
        this.refresh();
    }

    place(layer, monitor) {
        this.layer = layer;
        const parent = this.card.get_parent();
        if (parent)
            parent.remove_child(this.card);
        if (!layer)
            return;
        layer.add_child(this.card);
        this.card.set_position(Math.max(0, monitor.width - 260), Main.panel.height + 20);
    }

    call(bus, object, service, method, params) {
        return new Promise(resolve => {
            Gio.DBus.session.call(bus, object, service, method, params, null,
                Gio.DBusCallFlags.NO_AUTO_START, 700, this.cancel, (conn, res) => {
                    try {
                        resolve(conn.call_finish(res).recursiveUnpack()[0]);
                    } catch {
                        resolve(null);
                    }
                });
        });
    }

    async refresh() {
        if (!this.enabled || this.busy || this.cancel.is_cancelled())
            return;
        this.busy = true;
        try {
            const names = await this.call('org.freedesktop.DBus', '/org/freedesktop/DBus',
                'org.freedesktop.DBus', 'ListNames', null);
            if (!this.enabled || this.cancel.is_cancelled())
                return;
            const players = await Promise.all((names ?? [])
                .filter(name => name.startsWith('org.mpris.MediaPlayer2.'))
                .map(async name => ({name, props: await this.call(name, path,
                    'org.freedesktop.DBus.Properties', 'GetAll', new GLib.Variant('(s)', [iface]))})));
            if (!this.enabled || this.cancel.is_cancelled())
                return;
            const playing = p => p.props?.PlaybackStatus === 'Playing' && p.props.Metadata?.['xesam:title'];
            const current = players.find(p => p.name === this.bus && playing(p)) ??
                players.find(playing) ?? players.find(p => p.name === this.held &&
                    ['Paused', 'Stopped'].includes(p.props?.PlaybackStatus));
            if (!current || current.name !== this.held ||
                (!this.playing && current.props.PlaybackStatus === 'Playing'))
                this.held = null;
            this.bus = current?.name;
            this.playing = current?.props.PlaybackStatus === 'Playing';
            if (!current) {
                this.card.hide();
                return;
            }
            const meta = current.props.Metadata;
            // Some players clear metadata on Stop but still accept Play.
            if (meta?.['xesam:title']) {
                this.title.text = meta['xesam:title'];
                this.artist.text = (meta['xesam:artist'] ?? []).join(', ');
                this.artist.visible = !!this.artist.text;
            }
            this.toggle.icon_name = this.playing ? 'media-playback-pause-symbolic' : 'media-playback-start-symbolic';
            this.toggleButton.accessible_name = this.playing ? 'Пауза' : 'Воспроизвести';
            this.card.show();
        } catch (error) {
            if (this.enabled && !this.cancel.is_cancelled())
                this.card.hide();
        } finally {
            this.busy = false;
        }
    }

    async command(command) {
        if (!this.enabled || !this.bus)
            return;
        if (command === 'PlayPause' && this.playing)
            this.held = this.bus;
        await this.call(this.bus, path, iface, command, null);
        this.refresh();
    }

    destroy() {
        this.cancel.cancel();
        this.setEnabled(false);
        this.card.destroy();
    }
}
