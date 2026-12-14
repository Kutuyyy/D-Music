<div align="center">

<img src="src-tauri/icons/icon.png" alt="D-Music" width="220">

# D-Music

**Pemutar musik dan video YouTube yang ringan untuk Windows dan macOS, dengan downloader bawaan.**

Dengarkan musik, tonton video, kelola playlist, dan unduh lagu favoritmu
langsung dari satu jendela kecil yang selalu siap di atas aplikasi lain.

[![Release](https://img.shields.io/github/v/release/Kutuyyy/D-Music?style=flat-square)](https://github.com/Kutuyyy/D-Music/releases)
[![Platform](https://img.shields.io/badge/platform-Windows%20%2B%20macOS-blue?style=flat-square)](#instalasi)
[![Built with Tauri](https://img.shields.io/badge/built%20with-Tauri%20%2B%20Rust-orange?style=flat-square)](https://tauri.app)
[![License](https://img.shields.io/badge/license-MIT%20(shell)%20%2F%20UI%20proprietary-green?style=flat-square)](LICENSE)

[Unduh versi terbaru](https://github.com/Kutuyyy/D-Music/releases/latest) ·
[Laporkan bug](https://github.com/Kutuyyy/D-Music/issues) ·
[Donate](https://saweria.co/dimzhub)

</div>

---

## Kenapa D-Music?

Memutar musik dari YouTube biasanya berarti satu tab browser yang berat,
penuh rekomendasi, dan gampang tertutup tidak sengaja. D-Music mengambil
jalan lain: aplikasi desktop kecil berbasis Rust yang fokus pada satu hal,
yaitu memutar dan menyimpan musikmu dengan nyaman.

- **Ringan.** Shell Rust/Tauri hanya beberapa megabyte. Tidak membawa
  Chromium sendiri seperti aplikasi Electron, karena memakai WebView
  bawaan sistem (WebView2 di Windows, WKWebView di macOS).
- **Selalu di atas.** Jendela frameless yang bisa melayang di atas aplikasi
  lain, lengkap dengan Dynamic Island untuk kontrol cepat.
- **Downloader bawaan.** yt-dlp dan ffmpeg sudah termasuk, jadi lagu dan
  video bisa disimpan untuk didengarkan offline.

## Fitur

### Pemutar
- Putar musik dan video YouTube dari link, ID video, atau pencarian
  langsung di sidebar kanan, tanpa membuka browser.
- Mode video yang bisa dinyalakan dan dimatikan di tengah lagu tanpa
  memutus musik.
- Acak, ulang, volume, dan seek seperti pemutar musik pada umumnya.
- Dynamic Island: pill melayang di tengah atas layar yang membesar saat
  di-hover, bisa digeser ke mana saja.
- Tutup jendela berarti bersembunyi ke system tray, musik tetap jalan.
  Keluar sepenuhnya lewat menu tray.
- Tema, transparansi, dan blur kaca yang bisa diatur, bahasa Indonesia
  dan Inggris.

### Playlist
- Sidebar playlist ala pemutar musik modern: koleksi Semua, Musik, dan
  Video, plus playlist buatanmu sendiri.
- Urutan lagu bisa digeser dengan drag and drop.
- Tambahkan lagu dari hasil pencarian, link yang ditempel, atau menu
  tambah ke playlist di tiap baris.
- Link playlist yang dibagikan bisa dibuka langsung di aplikasi lewat
  deep link `d-music://playlist/<kode>`.

### Downloader
- Unduh satu lagu, beberapa lagu terpilih, atau seluruh isi playlist
  sekaligus.
- Audio MP3, M4A, atau Opus lengkap dengan cover dan metadata, atau
  video MP4 1080p, 720p, dan 480p.
- Auto-download: playlist tertentu bisa diatur agar lagu baru yang
  ditambahkan langsung terunduh audionya.
- Antrean unduhan dengan progres per lagu, tombol batal dan ulangi.
  Satu lagu gagal tidak menghentikan sisanya.
- Folder tujuan bisa dipilih sendiri, dengan opsi subfolder otomatis
  per playlist. Default-nya `Downloads\D-Music`.

## Instalasi

1. Unduh `D-Music-Setup-x.y.z.exe` dari halaman
   [Releases](https://github.com/Kutuyyy/D-Music/releases/latest).
2. Jalankan installer-nya. Instalasi per-user, tidak butuh hak admin.
3. Selesai. D-Music siap dipakai.

Memasang versi baru akan menimpa versi lama di tempat yang sama, dan
installer akan memberi tahu kalau versi yang terpasang lebih lama, sama,
atau lebih baru dari yang akan dipasang.

Ada juga versi portable dalam bentuk zip: ekstrak, lalu jalankan
`D-Music.exe` langsung tanpa instalasi. Folder `tools` di sebelahnya
jangan dipisah, isinya yt-dlp dan ffmpeg untuk fitur downloader.

D-Music membutuhkan Microsoft Edge WebView2 Runtime, yang sudah bawaan
Windows 11 dan sebagian besar Windows 10 yang terupdate. Kalau belum ada,
installer akan menawarkannya.

### macOS

1. Unduh `D-Music-x.y.z_universal.dmg` dari halaman
   [Releases](https://github.com/Kutuyyy/D-Music/releases/latest).
   Satu DMG untuk Mac Intel dan Apple Silicon.
2. Buka DMG-nya, seret D-Music ke folder Applications.
3. Pertama kali membuka, klik kanan ikon D-Music di Applications lalu
   pilih **Open**, dan konfirmasi **Open** sekali lagi. Langkah ini perlu
   karena aplikasi belum dinotarisasi Apple; sesudah itu D-Music terbuka
   seperti biasa. Ikon D-Music juga tinggal di menu bar untuk membuka
   jendela, Dynamic Island, dan Quit.
4. Kalau macOS tetap menolak, buka **System Settings > Privacy &
   Security**, gulir ke bawah, lalu klik **Open Anyway** di samping
   keterangan D-Music. Jalan pintas lewat Terminal:
   `xattr -cr /Applications/D-Music.app`, lalu buka aplikasinya lagi.

## Cara pakai singkat

| Aksi | Caranya |
| --- | --- |
| Cari lagu | Ikon kaca pembesar di kanan atas, atau sidebar kanan |
| Tambah dari link | Tempel link YouTube di kolom atas daftar lagu |
| Buat playlist | Tombol + Baru di sidebar kiri |
| Atur urutan | Seret pegangan di kiri baris lagu |
| Download banyak lagu | Tombol Pilih lagu, centang, lalu Download |
| Download satu playlist | Buka playlist-nya, lalu Download semua |
| Auto-download | Nyalakan toggle Auto-download di playlist pilihan |
| Sembunyi ke tray | Tutup jendela; buka lagi dari ikon tray |
| Keluar sepenuhnya | Menu tray, lalu Quit |

## Teknologi

- [Tauri v2](https://tauri.app) dan Rust untuk shell desktop: jendela
  frameless transparan, Dynamic Island, system tray, dan antrean
  downloader.
- [yt-dlp](https://github.com/yt-dlp/yt-dlp) dan
  [ffmpeg](https://ffmpeg.org) terbundel untuk mengunduh dan mengonversi
  audio/video.
- Antarmuka web yang dimuat dari server, sehingga perbaikan tampilan bisa
  dirilis tanpa pengguna memasang ulang aplikasi.

## Build dari sumber

Butuh Rust dan Node.js. Di Windows:

```powershell
npm install -g @tauri-apps/cli
# siapkan yt-dlp.exe dan ffmpeg.exe di folder tools\
cargo tauri build
```

Workflow GitHub Actions di repo ini membangun installer Windows dan
DMG macOS universal secara otomatis setiap ada tag versi baru.

## Donate

D-Music gratis dan open source. Kalau aplikasi ini menemani harimu dan
kamu ingin mendukung pengembangannya, kamu bisa donasi lewat
[Saweria](https://saweria.co/dimzhub). Terima kasih banyak.

## Code signing policy

Free code signing provided by [SignPath.io](https://about.signpath.io),
certificate by [SignPath Foundation](https://signpath.org).

- Committers and reviewers: [Kutuyyy](https://github.com/Kutuyyy)
- Approvers: [Kutuyyy](https://github.com/Kutuyyy)

D-Music does not collect personal data for advertising or tracking.
Account features only use the profile information needed to provide the
service, and the application can be uninstalled through Windows Settings.

## Lisensi

Kode shell desktop D-Music berlisensi MIT. Antarmuka, nama, logo, dan
workflow D-Music bersifat proprietary; antarmukanya dimuat dari server
resmi D-Music di music.dimzhub.my.id.
Lihat [LICENSE](LICENSE). yt-dlp dan ffmpeg adalah proyek open source
dengan lisensinya masing-masing.

D-Music adalah proyek independen dan tidak berafiliasi dengan YouTube
atau Google. Gunakan fitur downloader untuk konten yang memang berhak
kamu simpan.
