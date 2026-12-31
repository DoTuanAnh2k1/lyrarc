<div align="center">

<img src="./.github/readme-icon.svg" alt="" width="60" height="60">

<h1>Lyrarc</h1>

A native music client where lyrics rise along a curve and the cover jumps to the beat.

[Download](https://github.com/DoTuanAnh2k1/lyrarc/releases/latest) · [Changelog](CHANGELOG.md)

Free, open source and written in Rust.

<img width="820" alt="A cover jolting to the beat with waves running out around it, beside lyrics that rise along a curve" src="./.github/screenshots/beat.gif" />

</div>

## What it does

Lyrarc plays your own files, Spotify, Apple Music, YouTube Music, Deezer, Tidal, SoundCloud, Subsonic, Jellyfin and Plex,
and puts the song you are listening to in the middle of the screen.

- **Now playing opens by itself.** Pick a song and the cover, the lyrics and the queue stand side by side.
- **Lyrics follow a curve.** Whole lines light up at once, in colors taken from the cover, which also light the room
  behind them.
- **The cover moves to the music** (Linux only). It jolts on each kick and sends waves out around it. Lyrarc listens
  only to its own playback, never to the microphone, and keeps nothing.
- **Leave the pointer still** and everything but the song and its lyrics fades away, window buttons included.
- **Home is one search field.** Find a song, play it, or press its **+** to put it in a playlist.
- **The sidebar holds your playlists** and nothing else, your own first.
- **Artists come first.** Song lists name the artist in a column of its own, before the title.
- **Buttons in GNOME's top bar** change the song without opening the window.

<div align="center">
    <table>
      <tr>
        <td width="50%">
          <img alt="Now playing in teal, with the queue open on the right" src="./.github/screenshots/queue.png" />
        </td>
        <td width="50%">
          <img alt="Now playing in red, with the queue folded down to its covers" src="./.github/screenshots/queue-folded.png" />
        </td>
      </tr>
      <tr>
        <td width="50%">
          <img alt="Home with a search field, the songs it found and a menu of playlists open beside one of them" src="./.github/screenshots/home.png" />
        </td>
        <td width="50%">
          <img alt="A playlist whose songs name the artist before the title" src="./.github/screenshots/playlist.png" />
        </td>
      </tr>
      <tr>
        <td colspan="2" align="center">
          <img width="510" alt="A panel under GNOME's top bar with the cover, the song and buttons for shuffle, previous, pause, next, repeat and quit" src="./.github/screenshots/gnome-buttons.png" />
        </td>
      </tr>
    </table>
    <sub>The songs, artists and covers in these pictures are made up.</sub>
</div>

| Key | In Now playing |
| --- | --- |
| `F` | Open or close it |
| `F11` | Fill the whole screen |
| `L` | Show or hide the lyrics |
| `Q` | Fold or unfold the queue |

Anywhere else, `/` goes to the search field.

> [!IMPORTANT]
> **Lyrarc is not a piracy tool.**
>
> Lyrarc is not a platform for obtaining or sharing copyrighted material. We will not implement any functions that can be used to export decrypted streams, DRM licenses, content keys, or to convert protected streams into media files.
>
> Lyrarc is not designed to circumvent subscriptions or other restrictions put in place by music streaming platforms. If the service demands that you have a valid subscription in order to play back their tracks, so will Lyrarc.
>
> Features aimed at ripping, downloading, distributing, or gaining access to protected streaming content are out of scope for the project.

## Installation

Lyrarc is made for Linux and used every day on Ubuntu with GNOME. The downloads are for 64-bit PCs with glibc 2.39 or
newer, such as Ubuntu 24.04, Debian 13 and Fedora 40, and need a graphics driver with Vulkan. Downloads for macOS and
Windows start with version 1.1.0 and have had far less use.

### Ubuntu and Debian

Download the `.deb` from the [latest release](https://github.com/DoTuanAnh2k1/lyrarc/releases/latest) and install it:

```sh
sudo apt install ./lyrarc_*_amd64.deb
```

### Other distributions

Download the `.tar.gz`, unpack it and run the script inside. It installs into `~/.local` and needs no root:

```sh
tar xf lyrarc-*-linux-x86_64.tar.gz
cd lyrarc-*-linux-x86_64
./install.sh               # ./install.sh --uninstall takes it away again
```

Lyrarc does not update itself on Linux. Install a newer download over the old one.

### macOS

For macOS 11 or newer, on Apple silicon and Intel. Download the `.dmg` from the
[latest release](https://github.com/DoTuanAnh2k1/lyrarc/releases/latest) and drag Lyrarc into Applications. It carries no
Apple certificate, so macOS refuses to open it the first time. Open **System Settings → Privacy & Security** and choose
**Open Anyway**.

### Windows

For 64-bit PCs. Download the `windows-x86_64.zip` from the
[latest release](https://github.com/DoTuanAnh2k1/lyrarc/releases/latest), unpack it and run `lyrarc.exe`. It is not signed
either, so SmartScreen may ask first: choose **More info**, then **Run anyway**.

### Buttons in the top bar

Both Linux downloads carry a small extension for GNOME 46 to 50. Log out and back in once, then turn it on:

```sh
gnome-extensions enable lyrarc-controls@lyrarc
```

Without it, the tray icon opens a short text menu.

### Where it keeps things

Your settings, sign-ins and downloads are in folders named `sonora`, after the project Lyrarc grew out of. A few names
outside the app say the same, such as the one in Discord or in Spotify's device list. If you also have Sonora installed,
the two share those folders and take turns: while one is running, starting the other only brings up the running one.

### From source

You need [rustup](https://rustup.rs), a C++ compiler, `cmake`, `pkg-config` and the development packages for ALSA,
D-Bus, fontconfig, libxkbcommon, libxcb, libX11 and SQLite. The Linux packages are made on Debian or Ubuntu:

```sh
git clone https://github.com/DoTuanAnh2k1/lyrarc.git
cd lyrarc
cargo build --release --locked --package sonora
scripts/package-linux.sh target/release/sonora dist
```

The downloads for macOS and Windows come from the `package` workflow in this repository.

## Translations

<!-- i18n:start -->

| Language | Translated | Coverage |
| --- | --- | --- |
| English (`en-US`) | 1731/1731 | 100% |
| Deutsch (`de`) | 1484/1731 | 86% |
| Español (`es`) | 1673/1731 | 97% |
| Català (`ca`) | 1432/1731 | 83% |
| Français (`fr`) | 1399/1731 | 81% |
| Italiano (`it`) | 1399/1731 | 81% |
| Bahasa Indonesia (`id`) | 1685/1731 | 97% |
| 日本語 (`ja`) | 1399/1731 | 81% |
| 한국어 (`ko`) | 1724/1731 | 100% |
| Русский (`ru`) | 1478/1731 | 85% |
| Українська (`uk`) | 1418/1731 | 82% |
| Polski (`pl`) | 1399/1731 | 81% |
| Čeština (`cs`) | 1500/1731 | 87% |
| Português (Brasil) (`pt-BR`) | 1399/1731 | 81% |
| Português (Portugal) (`pt-PT`) | 1399/1731 | 81% |
| 简体中文 (`zh-CN`) | 1399/1731 | 81% |
| 繁體中文 (`zh-TW`) | 1670/1731 | 96% |
| Türkçe (`tr`) | 1691/1731 | 98% |
| Shqip (`sq`) | 1399/1731 | 81% |
| Tiếng Việt (`vi`) | 1404/1731 | 81% |
| فارسی (`fa`) | 1685/1731 | 97% |

<!-- i18n:end -->

## Credits

Lyrarc grew out of [Sonora](https://github.com/sonorahq/sonora) 0.55.2. Playback, sign-in, lyrics and search are the work
of the [Sonora contributors](https://github.com/sonorahq/sonora/graphs/contributors), and it would not exist without them.
Please report problems with Lyrarc [here](https://github.com/DoTuanAnh2k1/lyrarc/issues) and not to them.

It is built with the help of [Zed](https://github.com/zed-industries/zed) and its `gpui`, and
[yt-dlp](https://github.com/yt-dlp/yt-dlp), among others. What the app sends over the network, and to whom, is described in
the [privacy policy](docs/PRIVACY.md).

## License

Copyright (C) 2026 Sonora Contributors, and DoTuanAnh2k1 for the changes made in
Lyrarc. Lyrarc is a modified version of Sonora 0.55.2, first published in December 2026.

Both are free software, released under the [GNU General Public License version
3 or later](COPYING).

Lyrarc is an unofficial client and is not affiliated with Sonora or any music service.

The binary also embeds the [Inter](https://github.com/rsms/inter) and
[Bricolage Grotesque](https://github.com/ateliertriay/bricolage) typefaces (SIL
Open Font License 1.1) and four interchangeable icon sets:
[Lucide](https://lucide.dev) (ISC), [Iconoir](https://iconoir.com) (MIT),
[Remix Icon](https://remixicon.com) 4.8.0 (Apache 2.0) and the
[Solar](https://www.figma.com/community/file/1166831539721848736) Linear set
(CC BY 4.0, by 480 Design). Each pack keeps its licence beside its files in
`assets/icons`. [`docs/THIRD-PARTY.md`](docs/THIRD-PARTY.md) lists every bundled dependency.
