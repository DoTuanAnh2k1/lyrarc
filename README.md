<div align="center">

<img src="./.github/readme-icon.svg" alt="" width="60" height="60">

<h1>Lyrarc</h1>

A native music client where lyrics rise along a curve and the cover jumps to the beat.

[Download](https://github.com/DoTuanAnh2k1/lyrarc/releases/latest) · [Changelog](CHANGELOG.md)

An unofficial fork of [Sonora](https://github.com/sonorahq/sonora), written in Rust.

<img width="820" alt="A cover jolting to the beat with waves running out around it, beside lyrics that rise along a curve" src="./.github/screenshots/beat.gif" />

</div>

## What is different

Lyrarc starts from Sonora 0.55.2. Playback, sign-in, lyrics and search are Sonora's own work; what changed is the
screen you look at while a song plays, and how you reach it from the desktop.

- **Now playing opens by itself.** Pick a song and the cover, the lyrics and the queue stand side by side.
- **Lyrics follow a curve.** Whole lines light up at once, in colors taken from the cover.
- **The cover moves to the music** (Linux only). It jolts on each kick and sends waves out around it. Lyrarc listens
  only to its own playback, never to the microphone, and keeps nothing.
- **Leave the pointer still** and everything but the song and its lyrics fades away, window buttons included.
- **The queue folds** down to a strip of covers.
- **Buttons in GNOME's top bar** replace the tray's text menu.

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

> [!IMPORTANT]
> **Lyrarc is not a piracy tool.**
>
> Lyrarc is not a platform for obtaining or sharing copyrighted material. We will not implement any functions that can be used to export decrypted streams, DRM licenses, content keys, or to convert protected streams into media files.
>
> Lyrarc is not designed to circumvent subscriptions or other restrictions put in place by music streaming platforms. If the service demands that you have a valid subscription in order to play back their tracks, so will Lyrarc.
>
> Features aimed at ripping, downloading, distributing, or gaining access to protected streaming content are out of scope for the project.

## Installation

Lyrarc is made for Linux and used on Ubuntu with GNOME. The downloads are for 64-bit PCs with glibc 2.39 or newer, such
as Ubuntu 24.04, Debian 13 and Fedora 40, and need a graphics driver with Vulkan. macOS and Windows are untested; for
those, get [Sonora](https://github.com/sonorahq/sonora#installation).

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

Lyrarc does not update itself. Install a newer download over the old one.

### Buttons in the top bar

Both downloads carry a small extension for GNOME 46 to 50. Log out and back in once, then turn it on:

```sh
gnome-extensions enable lyrarc-controls@lyrarc
```

Without it, the tray icon opens a short text menu.

### Beside Sonora

Lyrarc keeps your settings, sign-ins and downloads in the same folders as Sonora, so you stay signed in when you switch.
The two take turns: while one is running, starting the other only brings up the running one. In a few places where the
name comes from Sonora's own services, such as Discord or the Spotify device list, you still read Sonora.

### From source

You need [rustup](https://rustup.rs), a C++ compiler, `cmake`, `pkg-config` and the development packages for ALSA,
D-Bus, fontconfig, libxkbcommon, libxcb, libX11 and SQLite. The packages are made on Debian or Ubuntu:

```sh
git clone https://github.com/DoTuanAnh2k1/lyrarc.git
cd lyrarc
cargo build --release --locked --package sonora
scripts/package-linux.sh target/release/sonora dist
```

## Translations

<!-- i18n:start -->

| Language | Translated | Coverage |
| --- | --- | --- |
| English (`en-US`) | 1730/1730 | 100% |
| Deutsch (`de`) | 1484/1730 | 86% |
| Español (`es`) | 1673/1730 | 97% |
| Català (`ca`) | 1432/1730 | 83% |
| Français (`fr`) | 1399/1730 | 81% |
| Italiano (`it`) | 1399/1730 | 81% |
| Bahasa Indonesia (`id`) | 1685/1730 | 97% |
| 日本語 (`ja`) | 1399/1730 | 81% |
| 한국어 (`ko`) | 1724/1730 | 100% |
| Русский (`ru`) | 1478/1730 | 85% |
| Українська (`uk`) | 1418/1730 | 82% |
| Polski (`pl`) | 1399/1730 | 81% |
| Čeština (`cs`) | 1500/1730 | 87% |
| Português (Brasil) (`pt-BR`) | 1399/1730 | 81% |
| Português (Portugal) (`pt-PT`) | 1399/1730 | 81% |
| 简体中文 (`zh-CN`) | 1399/1730 | 81% |
| 繁體中文 (`zh-TW`) | 1670/1730 | 97% |
| Türkçe (`tr`) | 1691/1730 | 98% |
| Shqip (`sq`) | 1399/1730 | 81% |
| Tiếng Việt (`vi`) | 1403/1730 | 81% |
| فارسی (`fa`) | 1685/1730 | 97% |

<!-- i18n:end -->

## Credits

Almost everything here is the work of the [Sonora contributors](https://github.com/sonorahq/sonora/graphs/contributors).
If you like the app, support [the original project](https://github.com/sonorahq/sonora). Please report problems with
Lyrarc [here](https://github.com/DoTuanAnh2k1/lyrarc/issues) and not to them.

Sonora itself is built with the help of [Zed](https://github.com/zed-industries/zed) and its `gpui`, and
[yt-dlp](https://github.com/yt-dlp/yt-dlp), among others. What the app sends over the network, and to whom, is described in
the [privacy policy](docs/PRIVACY.md).

## License

Copyright (C) 2026 Sonora Contributors, and DoTuanAnh2k1 for the changes made in
Lyrarc. Lyrarc is a modified version of Sonora 0.55.2, first published in December 2026.

Both are free software, released under the [GNU General Public License version
3 or later](COPYING).

Lyrarc is an unofficial client, and not affiliated with Sonora or any music service.

The binary also embeds the [Inter](https://github.com/rsms/inter) and
[Bricolage Grotesque](https://github.com/ateliertriay/bricolage) typefaces (SIL
Open Font License 1.1) and four interchangeable icon sets:
[Lucide](https://lucide.dev) (ISC), [Iconoir](https://iconoir.com) (MIT),
[Remix Icon](https://remixicon.com) 4.8.0 (Apache 2.0) and the
[Solar](https://www.figma.com/community/file/1166831539721848736) Linear set
(CC BY 4.0, by 480 Design). Each pack keeps its licence beside its files in
`assets/icons`. [`docs/THIRD-PARTY.md`](docs/THIRD-PARTY.md) lists every bundled dependency.
