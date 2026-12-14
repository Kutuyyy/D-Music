<div align="center">

<img src="assets/icon.png" alt="D-Music" width="180">

# D-Music

**Pemutar musik dan video YouTube yang ringan untuk Windows, macOS dan Linux,
dengan downloader bawaan.**

Dengarkan musik, tonton video, kelola playlist, dan unduh lagu favoritmu
langsung dari satu jendela kecil yang selalu siap di atas aplikasi lain.

[![Release](https://img.shields.io/github/v/release/Kutuyyy/D-Music?style=flat-square)](https://github.com/Kutuyyy/D-Music/releases)
[![Downloads](https://img.shields.io/github/downloads/Kutuyyy/D-Music/total?style=flat-square)](https://github.com/Kutuyyy/D-Music/releases)
[![Platform](https://img.shields.io/badge/platform-Windows%20%2B%20macOS%20%2B%20Linux-blue?style=flat-square)](#instalasi)
[![Built with Tauri](https://img.shields.io/badge/built%20with-Tauri%20%2B%20Rust-orange?style=flat-square)](https://tauri.app)
[![License](https://img.shields.io/badge/license-MIT%20(shell)%20%2F%20UI%20proprietary-green?style=flat-square)](LICENSE)

### [d-music.cv](https://d-music.cv)

**Website resmi D-Music.** Unduh aplikasinya, coba web app-nya langsung
dari browser, dan lihat hasil benchmark-nya, semua dari satu tempat.

[Website](https://d-music.cv) ·
[Web App](https://d-music.cv/?app=1) ·
[Benchmark](https://d-music.cv/benchmark) ·
[Unduh versi terbaru](https://github.com/Kutuyyy/D-Music/releases/latest) ·
[Laporkan bug](https://github.com/Kutuyyy/D-Music/issues) ·
[Donate](https://saweria.co/dimzhub)

[English](README.md) · **Bahasa Indonesia**

</div>

---

## Kenapa D-Music?

Memutar musik dari YouTube biasanya berarti satu tab browser yang berat,
penuh rekomendasi, dan gampang tertutup tidak sengaja. D-Music mengambil
jalan lain: aplikasi desktop kecil berbasis Rust yang fokus pada satu hal,
yaitu memutar dan menyimpan musikmu dengan nyaman.

- **Ringan.** Shell Rust/Tauri hanya beberapa megabyte. Tidak membawa
  Chromium sendiri seperti aplikasi Electron, karena memakai WebView
  bawaan sistem (WebView2 di Windows, WKWebView di macOS, WebKitGTK di Linux). Ada mode
  performa Light, Normal, dan High untuk menyesuaikan pemakaian RAM.
- **Selalu di atas.** Jendela frameless yang bisa melayang di atas aplikasi
  lain, lengkap dengan Dynamic Island untuk kontrol cepat.
- **Downloader bawaan.** yt-dlp dan ffmpeg sudah termasuk, jadi lagu dan
  video bisa disimpan dan diputar offline tanpa streaming ulang.
- **Selalu mutakhir.** Antarmuka dimuat dari server resmi, jadi perbaikan
  tampilan sampai ke pengguna tanpa memasang ulang. Aplikasi desktopnya
  sendiri memeriksa rilis terbaru dan menawarkan update.

## Fitur

### Pemutar
- Putar musik dan video YouTube dari link, ID video, atau pencarian
  langsung di sidebar kanan, tanpa membuka browser.
- Mode video yang bisa dinyalakan dan dimatikan di tengah lagu tanpa
  memutus musik, lengkap dengan fullscreen.
- Mode putar sesuai urutan, acak, ulang, dan ulang satu lagu, plus volume
  dan seek seperti pemutar musik pada umumnya.
- Dynamic Island: pill melayang di tengah atas layar yang membesar saat
  di-hover atau diketuk, bisa digeser ke mana saja, ukuran dan
  transparansinya bisa diatur.
- Tutup jendela berarti bersembunyi ke system tray, musik tetap jalan.
  Keluar sepenuhnya lewat menu tray.
- Tema, transparansi, dan blur kaca yang bisa diatur, bahasa Indonesia
  dan Inggris.

### Playlist dan profil
- Sidebar playlist ala pemutar musik modern: koleksi Semua, Musik, dan
  Video, plus playlist buatanmu sendiri.
- Urutan lagu bisa digeser dengan drag and drop.
- Tambahkan lagu dari hasil pencarian, link yang ditempel, atau menu
  tambah ke playlist di tiap baris.
- Bagikan playlist lewat link pendek. Link yang dibuka akan menawarkan
  membuka aplikasi D-Music yang terinstall lewat deep link
  `d-music://playlist/<kode>`.
- Login Google untuk profil, foto, dan playlist yang tersimpan di akun,
  plus playlist global yang bisa dilihat semua pengguna web app.

### Downloader
- Unduh satu lagu, beberapa lagu terpilih, atau seluruh isi playlist
  sekaligus.
- Audio MP3, M4A, atau Opus lengkap dengan cover dan metadata, atau
  video MP4 1080p, 720p, dan 480p.
- Lagu yang sudah terunduh ditandai dan diputar dari file lokal, jadi
  tidak memakan kuota lagi.
- Auto-download: playlist tertentu bisa diatur agar lagu baru yang
  ditambahkan langsung terunduh audionya.
- Antrean unduhan dengan progres per lagu, tombol batal dan ulangi.
  Satu lagu gagal tidak menghentikan sisanya.
- Folder tujuan rapi per playlist di `Downloads\D-Music`, dan bisa
  dipilih sendiri.

## Benchmark

Memutar lagu yang sama selama 60 detik, diukur dari median private
memory **seluruh proses** tiap aplikasi (bukan proses utamanya saja),
satu kali jalan pada 14 Desember 2026:

| Aplikasi | RAM | CPU |
| --- | ---: | ---: |
| **D-Music** | **351,8 MB** | **0,13%** |
| Spotify | 708,9 MB | 0,35% |
| YouTube (Brave) | 867,4 MB | 0,56% |
| YouTube Music (Brave) | 882,0 MB | 0,11% |
| YouTube (Chrome) | 906,1 MB | 0,53% |
| YouTube Music (Chrome) | 951,8 MB | 0,17% |

Artinya D-Music memakai RAM **sekitar 2x lebih ringan dari Spotify** dan
**2,4 sampai 2,7x lebih ringan dari YouTube di browser**, hemat 50
sampai 63%. Grafik, tabel lengkap, cara mengukur, data mentah per detik,
dan paket benchmark yang bisa kamu jalankan sendiri ada di
[d-music.cv/benchmark](https://d-music.cv/benchmark).

Transparansi keamanan: installer D-Music 1.4.2 dipindai
[VirusTotal](https://www.virustotal.com/gui/file/b549fae39f4e2a09c3f4af10882e35bcacb5834b196239a46d694381edc6c66a)
dengan hasil 1 dari 66 mesin menandai (Trapmine, skor machine learning
untuk installer baru yang belum ditandatangani); 65 mesin lain bersih.

## Instalasi

### Windows

1. Unduh `D-Music_<versi>_x64-setup.exe` dari halaman
   [Releases](https://github.com/Kutuyyy/D-Music/releases/latest).
2. Jalankan installer-nya. Instalasi per-user, tidak butuh hak admin,
   dan terpasang di `%LOCALAPPDATA%\Programs\D-Music`.
3. Selesai. D-Music siap dipakai, dan akan menawarkan update sendiri
   saat versi baru keluar.

Memasang versi baru akan menimpa versi lama di tempat yang sama. Ada juga
`D-Music.exe` di halaman rilis untuk yang ingin menjalankan langsung
tanpa instalasi.

D-Music membutuhkan Microsoft Edge WebView2 Runtime, yang sudah bawaan
Windows 11 dan sebagian besar Windows 10 yang terupdate. Kalau belum ada,
installer akan menawarkannya.

### macOS

1. Unduh `D-Music_<versi>_universal.dmg` dari halaman
   [Releases](https://github.com/Kutuyyy/D-Music/releases).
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

![Panduan membuka D-Music di macOS](docs/panduan-mac-d-music.png)

### Linux

Dua build tersedia di halaman
[Releases](https://github.com/Kutuyyy/D-Music/releases/latest):

- **AppImage** (semua distro, tanpa install): unduh
  `D-Music_<versi>_amd64.AppImage`, beri izin eksekusi
  (`chmod +x D-Music_*.AppImage`), lalu jalankan.
- **.deb** (Debian/Ubuntu): unduh `D-Music_<versi>_amd64.deb` dan
  pasang dengan `sudo apt install ./D-Music_<versi>_amd64.deb`.
  Dependensinya WebKitGTK 4.1, GTK 3 dan libayatana-appindicator,
  ditarik otomatis oleh apt.

System tray butuh host AppIndicator/StatusNotifier (bawaan KDE dan
kebanyakan desktop; di GNOME pasang ekstensi AppIndicator).

Tidak mau install? [Web App](https://d-music.cv/?app=1) bisa
langsung dipakai dari browser.

## Cara pakai singkat

| Aksi | Caranya |
| --- | --- |
| Cari lagu | Ikon kaca pembesar di kanan atas, atau sidebar kanan |
| Tambah dari link | Tempel link YouTube di kolom atas daftar lagu |
| Buat playlist | Tombol + Baru di sidebar kiri |
| Atur urutan | Seret pegangan di kiri baris lagu |
| Bagikan playlist | Tombol bagikan di playlist, salin link pendeknya |
| Download banyak lagu | Tombol Pilih lagu, centang, lalu Download |
| Download satu playlist | Buka playlist-nya, lalu Download semua |
| Auto-download | Nyalakan toggle Auto-download di playlist pilihan |
| Sembunyi ke tray | Tutup jendela; buka lagi dari ikon tray |
| Keluar sepenuhnya | Menu tray, lalu Quit |

## Teknologi

- [Tauri v2](https://tauri.app) dan Rust untuk shell desktop: jendela
  frameless transparan, Dynamic Island, system tray, deep link, dan
  antrean downloader.
- [yt-dlp](https://github.com/yt-dlp/yt-dlp) dan
  [ffmpeg](https://ffmpeg.org) terbundel untuk mengunduh dan mengonversi
  audio/video.
- Antarmuka web yang dimuat dari server resmi
  [d-music.cv](https://d-music.cv), sehingga perbaikan
  tampilan bisa dirilis tanpa pengguna memasang ulang aplikasi.

## Build dari sumber

Butuh Rust dan Node.js. Di Windows:

```powershell
npm install -g @tauri-apps/cli
# siapkan yt-dlp.exe dan ffmpeg.exe di folder tools\
cargo tauri build
```

Workflow GitHub Actions di repo ini membangun installer Windows,
DMG macOS universal dan AppImage/.deb Linux secara otomatis setiap
ada tag versi baru.

## Donate

D-Music gratis dipakai. Kalau aplikasi ini menemani harimu dan kamu
ingin mendukung pengembangannya, kamu bisa donasi lewat
[Saweria](https://saweria.co/dimzhub). Terima kasih banyak.

## Code signing policy

D-Music sedang mengajukan free code signing dari
[SignPath.io](https://about.signpath.io), dengan sertifikat oleh
[SignPath Foundation](https://signpath.org). Selama pengajuan belum
disetujui, binary rilis Windows belum ditandatangani secara digital.

Committers and reviewers: [Kutuyyy](https://github.com/Kutuyyy)

Approvers: [Kutuyyy](https://github.com/Kutuyyy)

D-Music does not collect personal data for advertising or tracking.
Account features only use the profile information needed to provide the
service, and the application can be uninstalled through Windows Settings
(on macOS, drag D-Music from Applications to the Trash).

## Lisensi

Kode shell desktop D-Music berlisensi MIT. Antarmuka, nama, logo, dan
workflow D-Music bersifat proprietary; antarmukanya dimuat dari server
resmi D-Music di d-music.cv.
Lihat [LICENSE](LICENSE). yt-dlp dan ffmpeg adalah proyek open source
dengan lisensinya masing-masing.

D-Music adalah proyek independen dan tidak berafiliasi dengan YouTube
atau Google. Gunakan fitur downloader untuk konten yang memang berhak
kamu simpan.
