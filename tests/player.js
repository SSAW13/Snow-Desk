// Exercise the real polling and playback logic without a running GNOME Shell.
import GLib from 'gi://GLib';
import Gio from 'gi://Gio';
const source = new TextDecoder().decode(GLib.file_get_contents('linux/player.js')[1]);
const Player = new Function('GLib', 'Gio', source.replace(/^import .*$/gm, '')
    .replace('export class DesktopPlayer', 'return class DesktopPlayer'))(GLib, Gio);
const p = Object.create(Player.prototype);
p.cancel = new Gio.Cancellable();
p.card = {show() { this.visible = true; }, hide() { this.visible = false; }, hover: false};
p.toggle = {};
p.toggleButton = {};
p.title = {};
p.artist = {};
const bus = 'org.mpris.MediaPlayer2.Test';
let names = [];
let status = 'Stopped';
let title = 'Снег';
let last = '';
p.call = async (target, path, iface, method) => {
    if (method === 'ListNames')
        return names;
    if (method === 'GetAll')
        return {PlaybackStatus: status, Metadata: {'xesam:title': title, 'xesam:artist': ['А', 'Б']}};
    if (target !== bus)
        throw Error('Wrong player');
    last = method;
    if (method === 'PlayPause')
        status = status === 'Playing' ? 'Paused' : 'Playing';
};
async function check(name, visible) {
    while (p.busy)
        await Promise.resolve();
    await p.refresh();
    if (p.card.visible !== visible)
        throw Error(name);
    print('OK ' + name);
}
await check('no session', false);
names = [bus];
await check('stopped', false);
status = 'Playing';
await check('playing', true);
if (p.title.text !== title || p.artist.text !== 'А, Б')
    throw Error('metadata');
p.card.hover = true;
for (const command of ['Previous', 'Next']) {
    await p.command(command);
    if (last !== command)
        throw Error(command);
}
await p.command('PlayPause');
await check('resume under cursor', true);
await p.command('PlayPause');
await check('resumed', true);
status = 'Paused';
await check('external pause', false);
p.card.hover = false;
status = 'Playing';
title = '';
await check('missing title', false);
