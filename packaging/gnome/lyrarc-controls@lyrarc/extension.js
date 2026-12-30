// Playback buttons for Lyrarc in GNOME's top bar. A tray menu can only list lines of text, so this
// stands in for it: the song, its buttons and nothing else. It talks to Lyrarc over MPRIS, shows only
// while Lyrarc runs, and takes Lyrarc's own tray icon out of sight for as long as it does.

import Clutter from 'gi://Clutter';
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import GObject from 'gi://GObject';
import Pango from 'gi://Pango';
import Shell from 'gi://Shell';
import St from 'gi://St';

import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import * as PanelMenu from 'resource:///org/gnome/shell/ui/panelMenu.js';
import * as PopupMenu from 'resource:///org/gnome/shell/ui/popupMenu.js';
import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';

const NAME = 'org.mpris.MediaPlayer2.lyrarc';
const PATH = '/org/mpris/MediaPlayer2';
const PLAYER = 'org.mpris.MediaPlayer2.Player';
const APP = 'org.mpris.MediaPlayer2';
const DESKTOP = 'lyrarc.desktop';
// what Lyrarc calls itself in the tray
const TRAY_ID = 'lyrarc';
const REPEATS = ['None', 'Playlist', 'Track'];
const DIMMED = 130;

function box(vertical, spacing, style = '') {
    return new St.Widget({
        style_class: style,
        x_expand: true,
        layout_manager: new Clutter.BoxLayout({
            orientation: vertical ? Clutter.Orientation.VERTICAL : Clutter.Orientation.HORIZONTAL,
            spacing,
        }),
    });
}

function button(icon, name, style, clicked) {
    const made = new St.Button({
        style_class: `lyrarc-button ${style}`,
        child: new St.Icon({icon_name: icon}),
        accessible_name: name,
        can_focus: true,
        x_align: Clutter.ActorAlign.CENTER,
        y_align: Clutter.ActorAlign.CENTER,
    });
    made.connect('clicked', clicked);
    return made;
}

// Shows whether a mode is on: its button stands out, and is dimmed while it is off.
function light(made, on) {
    made.checked = on;
    made.child.opacity = on ? 255 : DIMMED;
}

function line(style) {
    const label = new St.Label({style_class: style, x_expand: true});
    label.clutter_text.ellipsize = Pango.EllipsizeMode.END;
    return label;
}

const Controls = GObject.registerClass(
class LyrarcControls extends PanelMenu.Button {
    _init() {
        super._init(0.5, 'Lyrarc');
        this.add_child(new St.Icon({
            icon_name: 'lyrarc',
            fallback_icon_name: 'audio-x-generic-symbolic',
            style_class: 'system-status-icon',
        }));

        const panel = box(true, 12, 'lyrarc-panel');
        const section = new PopupMenu.PopupMenuSection();
        section.actor.add_child(panel);
        this.menu.addMenuItem(section);

        const top = box(false, 6);
        this._cover = new St.Widget({style_class: 'lyrarc-cover'});
        this._title = line('lyrarc-title');
        this._artist = line('lyrarc-artist');
        const words = box(true, 2);
        words.y_align = Clutter.ActorAlign.CENTER;
        words.add_child(this._title);
        words.add_child(this._artist);
        const inside = box(false, 10);
        inside.add_child(this._cover);
        inside.add_child(words);
        const song = new St.Button({
            style_class: 'lyrarc-song',
            child: inside,
            accessible_name: 'Lyrarc',
            can_focus: true,
            x_expand: true,
        });
        song.connect('clicked', () => {
            this.menu.close();
            Shell.AppSystem.get_default().lookup_app(DESKTOP)?.activate();
        });
        top.add_child(song);
        const quit = button('system-shutdown-symbolic', 'Quit Lyrarc', 'lyrarc-quit', () => {
            this.menu.close();
            this._call(APP, 'Quit');
        });
        quit.y_align = Clutter.ActorAlign.START;
        top.add_child(quit);
        panel.add_child(top);

        const row = box(false, 6);
        row.x_align = Clutter.ActorAlign.CENTER;
        this._shuffle = button('media-playlist-shuffle-symbolic', 'Shuffle', '', () =>
            this._set('Shuffle', GLib.Variant.new_boolean(!this._get('Shuffle'))));
        this._play = button('media-playback-start-symbolic', 'Play', 'lyrarc-play', () =>
            this._call(PLAYER, 'PlayPause'));
        this._repeat = button('media-playlist-repeat-symbolic', 'Repeat', '', () => {
            const now = REPEATS.indexOf(this._get('LoopStatus'));
            this._set('LoopStatus',
                GLib.Variant.new_string(REPEATS[(now + 1) % REPEATS.length]));
        });
        row.add_child(this._shuffle);
        row.add_child(button('media-skip-backward-symbolic', 'Previous', '', () =>
            this._call(PLAYER, 'Previous')));
        row.add_child(this._play);
        row.add_child(button('media-skip-forward-symbolic', 'Next', '', () =>
            this._call(PLAYER, 'Next')));
        row.add_child(this._repeat);
        panel.add_child(row);

        this.visible = false;
    }

    // Follows `proxy`, or stands aside while Lyrarc does not run.
    follow(proxy) {
        this._proxy?.disconnectObject(this);
        this._proxy = proxy;
        proxy?.connectObject('g-properties-changed', () => this._refresh(), this);
        this.visible = proxy !== null;
        if (proxy)
            this._refresh();
        else
            this.menu.close();
    }

    _get(property) {
        return this._proxy?.get_cached_property(property)?.deepUnpack();
    }

    _call(iface, method) {
        this._send(iface, method, null);
    }

    _set(property, value) {
        this._send('org.freedesktop.DBus.Properties', 'Set',
            new GLib.Variant('(ssv)', [PLAYER, property, value]));
    }

    _send(iface, method, body) {
        Gio.DBus.session.call(NAME, PATH, iface, method, body, null, Gio.DBusCallFlags.NO_AUTO_START,
            -1, null, (bus, result) => {
                try {
                    bus.call_finish(result);
                } catch (error) {
                    console.warn(`lyrarc-controls: ${method}: ${error.message}`);
                }
            });
    }

    _refresh() {
        const song = this._proxy?.get_cached_property('Metadata')?.recursiveUnpack() ?? {};
        this._title.text = song['xesam:title'] || 'Lyrarc';
        this._artist.text = (song['xesam:artist'] ?? []).join(', ');
        this._artist.visible = this._artist.text !== '';
        const art = song['mpris:artUrl'];
        if (art !== this._art) {
            this._art = art;
            this._cover.style = art ? `background-image: url("${art.replace(/["\\\n]/g, '')}");` : null;
        }
        const playing = this._get('PlaybackStatus') === 'Playing';
        this._play.child.icon_name =
            playing ? 'media-playback-pause-symbolic' : 'media-playback-start-symbolic';
        this._play.accessible_name = playing ? 'Pause' : 'Play';
        light(this._shuffle, this._get('Shuffle') === true);
        const repeat = this._get('LoopStatus') ?? 'None';
        light(this._repeat, repeat !== 'None');
        this._repeat.child.icon_name = repeat === 'Track'
            ? 'media-playlist-repeat-song-symbolic' : 'media-playlist-repeat-symbolic';
    }

    destroy() {
        this._proxy?.disconnectObject(this);
        this._proxy = null;
        super.destroy();
    }
});

export default class LyrarcControlsExtension extends Extension {
    enable() {
        this._controls = new Controls();
        Main.panel.addToStatusArea(this.uuid, this._controls);
        this._met = new Set();
        for (const side of [Main.panel._leftBox, Main.panel._centerBox, Main.panel._rightBox]) {
            side.connectObject('child-added', (_, container) => this._meet(container), this);
            side.get_children().forEach(container => this._meet(container));
        }
        this._watch = Gio.bus_watch_name(Gio.BusType.SESSION, NAME, Gio.BusNameWatcherFlags.NONE,
            () => this._appeared(), () => this._vanished());
    }

    disable() {
        Gio.bus_unwatch_name(this._watch);
        this._cancel?.cancel();
        this._cancel = null;
        for (const side of [Main.panel._leftBox, Main.panel._centerBox, Main.panel._rightBox])
            side.disconnectObject(this);
        this._running = false;
        this._cover();
        this._met.forEach(icon => icon.disconnectObject(this));
        this._met = null;
        this._controls.destroy();
        this._controls = null;
    }

    _appeared() {
        this._cancel?.cancel();
        const cancel = this._cancel = new Gio.Cancellable();
        Gio.DBusProxy.new_for_bus(Gio.BusType.SESSION, Gio.DBusProxyFlags.DO_NOT_AUTO_START, null,
            NAME, PATH, PLAYER, cancel, (_, result) => {
                try {
                    const proxy = Gio.DBusProxy.new_for_bus_finish(result);
                    if (cancel.is_cancelled())
                        return;
                    this._running = true;
                    this._controls.follow(proxy);
                    this._cover();
                } catch (error) {
                    if (!cancel.is_cancelled())
                        console.warn(`lyrarc-controls: ${error.message}`);
                }
            });
    }

    _vanished() {
        this._cancel?.cancel();
        this._running = false;
        this._controls?.follow(null);
        this._cover();
    }

    // Looks out for a tray icon, which tells whose it is only once it shows.
    _meet(container) {
        const icon = container.child;
        if (!icon || !('_indicator' in icon))
            return;
        if (this._met.has(icon))
            return;
        this._met.add(icon);
        icon.connectObject(
            'notify::visible', () => this._cover(),
            'destroy', () => this._met.delete(icon), this);
        this._cover();
    }

    // Takes Lyrarc's tray icon out of sight while the buttons stand in for it. Only the space it
    // stands in is hidden: the icon itself is left as the tray keeps it.
    _cover() {
        for (const icon of this._met) {
            if (icon._indicator?.id === TRAY_ID)
                icon.container.visible = !this._running;
        }
    }
}
