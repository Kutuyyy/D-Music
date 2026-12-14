<div align="center">

<img src="assets/icon.png" alt="D-Music" width="180">

# D-Music

**A lightweight YouTube music and video player for Windows, macOS and Linux,
with a built-in downloader.**

Listen to music, watch videos, manage playlists, and download your
favorite songs from one small window that stays ready on top of your
other apps.

[![Release](https://img.shields.io/github/v/release/Kutuyyy/D-Music?style=flat-square)](https://github.com/Kutuyyy/D-Music/releases)
[![Downloads](https://img.shields.io/github/downloads/Kutuyyy/D-Music/total?style=flat-square)](https://github.com/Kutuyyy/D-Music/releases)
[![Platform](https://img.shields.io/badge/platform-Windows%20%2B%20macOS%20%2B%20Linux-blue?style=flat-square)](#installation)
[![Built with Tauri](https://img.shields.io/badge/built%20with-Tauri%20%2B%20Rust-orange?style=flat-square)](https://tauri.app)
[![License](https://img.shields.io/badge/license-MIT%20(shell)%20%2F%20UI%20proprietary-green?style=flat-square)](LICENSE)

### [d-music.cv](https://d-music.cv)

**The official D-Music website.** Download the app, try the web app
right in your browser, and see the benchmark results, all in one place.

[Website](https://d-music.cv) ·
[Web App](https://d-music.cv/?app=1) ·
[Benchmark](https://d-music.cv/benchmark) ·
[Download latest release](https://github.com/Kutuyyy/D-Music/releases/latest) ·
[Report a bug](https://github.com/Kutuyyy/D-Music/issues) ·
[Donate](https://saweria.co/dimzhub)

**English** · [Bahasa Indonesia](README.id.md)

</div>

---

## Why D-Music?

Playing music from YouTube usually means one heavy browser tab, full of
recommendations and easy to close by accident. D-Music takes another
path: a small Rust desktop app focused on one thing, playing and saving
your music comfortably.

- **Lightweight.** The Rust/Tauri shell is only a few megabytes. It does
  not bundle its own Chromium like Electron apps, because it uses the
  system WebView (WebView2 on Windows, WKWebView on macOS, WebKitGTK on Linux). Light,
  Normal, and High performance modes let you tune RAM usage.
- **Always on top.** A frameless window that floats above other apps,
  with a Dynamic Island for quick controls.
- **Built-in downloader.** yt-dlp and ffmpeg are included, so songs and
  videos can be saved and played offline without streaming again.
- **Always up to date.** The interface loads from the official server, so
  UI fixes reach you without reinstalling. The desktop app itself checks
  for new releases and offers updates.

## Features

### Player
- Play YouTube music and videos from a link, a video ID, or search in the
  right sidebar, without opening a browser.
- Toggle video on and off mid-song without interrupting the music,
  including fullscreen.
- Play in order, shuffle, repeat, and repeat-one modes, plus volume and
  seek like any music player.
- Dynamic Island: a floating pill at the top center of the screen that
  expands on hover or tap, can be dragged anywhere, and has adjustable
  size and transparency.
- Closing the window hides D-Music to the system tray while music keeps
  playing. Quit fully from the tray menu.
- Adjustable theme, transparency, and glass blur, in English and
  Indonesian.

### Playlists and profile
- A modern playlist sidebar: All, Music, and Video collections, plus
  your own playlists.
- Drag and drop to reorder songs.
- Add songs from search results, a pasted link, or the add-to-playlist
  menu on each row.
- Share playlists with a short link. Opening one offers to open the
  installed D-Music app via the `d-music://playlist/<code>` deep link.
- Sign in with Google for your profile, photo, and account playlists,
  plus global playlists everyone can see in the web app.

### Downloader
- Download one song, several selected songs, or a whole playlist at once.
- MP3, M4A, or Opus audio with cover art and metadata, or MP4 video at
  1080p, 720p, and 480p.
- Downloaded songs are marked and played from the local file, so they do
  not use your data again.
- Auto-download: mark a playlist so newly added songs download their
  audio automatically.
- A download queue with per-song progress, cancel, and retry. One failed
  song does not stop the rest.
- Downloads are organized per playlist under `Downloads\D-Music`, and
  the folder can be changed.

## Benchmark

Playing the same song for 60 seconds, measured as the median private
memory of **all processes** of each app (not just the main process), in
a single run on 14 December 2026:

| App | RAM | CPU |
| --- | ---: | ---: |
| **D-Music** | **351.8 MB** | **0.13%** |
| Spotify | 708.9 MB | 0.35% |
| YouTube (Brave) | 867.4 MB | 0.56% |
| YouTube Music (Brave) | 882.0 MB | 0.11% |
| YouTube (Chrome) | 906.1 MB | 0.53% |
| YouTube Music (Chrome) | 951.8 MB | 0.17% |

That means D-Music uses **about 2x less RAM than Spotify** and **2.4 to
2.7x less than YouTube in a browser**, saving 50 to 63%. Charts, the
full table, the measurement method, raw per-second data, and a
benchmark package you can run yourself are at
[d-music.cv/benchmark](https://d-music.cv/benchmark).

Security transparency: the D-Music 1.4.2 installer was scanned by
[VirusTotal](https://www.virustotal.com/gui/file/b549fae39f4e2a09c3f4af10882e35bcacb5834b196239a46d694381edc6c66a)
with 1 of 66 engines flagging it (Trapmine, a machine-learning score for
a new unsigned installer); the other 65 engines are clean.

## Installation

### Windows

1. Download `D-Music_<version>_x64-setup.exe` from the
   [Releases](https://github.com/Kutuyyy/D-Music/releases/latest) page.
2. Run the installer. It installs per-user, needs no admin rights, and
   lands in `%LOCALAPPDATA%\Programs\D-Music`.
3. Done. D-Music is ready, and will offer updates itself when a new
   version is out.

Installing a newer version overwrites the old one in place. A standalone
`D-Music.exe` is also on the release page if you prefer running without
installing.

D-Music needs the Microsoft Edge WebView2 Runtime, which ships with
Windows 11 and most up-to-date Windows 10 installs. If it is missing,
the installer will offer it.

### macOS

1. Download `D-Music_<version>_universal.dmg` from the
   [Releases](https://github.com/Kutuyyy/D-Music/releases) page. One DMG
   for both Intel and Apple Silicon Macs.
2. Open the DMG and drag D-Music into the Applications folder.
3. On first launch, right-click the D-Music icon in Applications, choose
   **Open**, and confirm **Open** once more. This step is needed because
   the app is not yet notarized by Apple; after that, D-Music opens
   normally. Its icon also lives in the menu bar for opening the window,
   the Dynamic Island, and Quit.
4. If macOS still refuses, open **System Settings > Privacy &
   Security**, scroll down, and click **Open Anyway** next to the D-Music
   entry. A Terminal shortcut: `xattr -cr /Applications/D-Music.app`,
   then open the app again.

![Opening D-Music on macOS](docs/panduan-mac-d-music.png)

### Linux

Two builds are on the
[Releases](https://github.com/Kutuyyy/D-Music/releases/latest) page:

- **AppImage** (any distro, no install): download
  `D-Music_<version>_amd64.AppImage`, make it executable
  (`chmod +x D-Music_*.AppImage`), then run it.
- **.deb** (Debian/Ubuntu): download `D-Music_<version>_amd64.deb` and
  install it with `sudo apt install ./D-Music_<version>_amd64.deb`.
  It depends on WebKitGTK 4.1, GTK 3 and libayatana-appindicator,
  which apt pulls in automatically.

The system tray needs an AppIndicator/StatusNotifier host (built into
KDE and most desktops; on GNOME install the AppIndicator extension).

Don't want to install? The [Web App](https://d-music.cv/?app=1) runs
right in your browser.

## Quick usage

| Action | How |
| --- | --- |
| Search for a song | Magnifier icon at the top right, or the right sidebar |
| Add from a link | Paste a YouTube link into the field above the song list |
| Create a playlist | The + New button in the left sidebar |
| Reorder songs | Drag the handle on the left of a song row |
| Share a playlist | Share button on the playlist, copy the short link |
| Download many songs | Select songs, tick them, then Download |
| Download a playlist | Open the playlist, then Download all |
| Auto-download | Turn on the Auto-download toggle on a playlist |
| Hide to tray | Close the window; reopen from the tray icon |
| Quit completely | Tray menu, then Quit |

## Technology

- [Tauri v2](https://tauri.app) and Rust for the desktop shell:
  transparent frameless window, Dynamic Island, system tray, deep links,
  and the download queue.
- Bundled [yt-dlp](https://github.com/yt-dlp/yt-dlp) and
  [ffmpeg](https://ffmpeg.org) for downloading and converting
  audio/video.
- A web interface loaded from the official server,
  [d-music.cv](https://d-music.cv), so UI fixes can ship without users
  reinstalling the app.

## Building from source

You need Rust and Node.js. On Windows:

```powershell
npm install -g @tauri-apps/cli
# place yt-dlp.exe and ffmpeg.exe in the tools\ folder
cargo tauri build
```

The GitHub Actions workflow in this repository builds the Windows
installer, the universal macOS DMG and the Linux AppImage/.deb
automatically on every version tag.

## Donate

D-Music is free to use. If it keeps your day company and you would like
to support its development, you can donate via
[Saweria](https://saweria.co/dimzhub). Thank you very much.

## Code signing policy

D-Music is applying for free code signing provided by
[SignPath.io](https://about.signpath.io), with a certificate by
[SignPath Foundation](https://signpath.org). Until the application is
approved, Windows release binaries are not yet code-signed.

Committers and reviewers: [Kutuyyy](https://github.com/Kutuyyy)

Approvers: [Kutuyyy](https://github.com/Kutuyyy)

D-Music does not collect personal data for advertising or tracking.
Account features only use the profile information needed to provide the
service, and the application can be uninstalled through Windows Settings
(on macOS, drag D-Music from Applications to the Trash).

## License

The D-Music desktop shell source code is licensed under MIT. The
D-Music interface, name, logo, and workflows are proprietary; the
interface is loaded from the official D-Music server at d-music.cv.
See [LICENSE](LICENSE). yt-dlp and ffmpeg are open source projects under
their own licenses.

D-Music is an independent project and is not affiliated with YouTube or
Google. Use the downloader only for content you have the right to save.
