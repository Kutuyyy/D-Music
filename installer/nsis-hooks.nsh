; Hook NSIS bundler Tauri: folder install D-Music, migrasi folder lama
; YouTube Ringan, dan registrasi deep link d-music://.
;
; Anti dialog mentah NSIS "Error opening file for writing ... Abort/Retry/
; Ignore" saat upgrade (kambuh di v1.5.5): proses lama ditutup BERURUTAN
; (aplikasi dulu sampai benar-benar mati, baru yt-dlp/ffmpeg anaknya),
; loop sampai KETIGA exe lama terhapus (termasuk D-Music.exe — dulu tidak
; dicek, jadi aplikasi tray yang selamat bisa memulai download/ffmpeg
; lagi di antara preinstall dan penulisan file). Bila sesudah loop masih
; ada file terkunci, file itu di-Rename ke *.old-<n> (Windows mengizinkan
; rename exe yang sedang berjalan) sehingga instruksi File menulis file
; segar tanpa dialog mentah; sisa *.old-* dibersihkan di POSTINSTALL.
; Pesan ramah Retry/Cancel hanya muncul bila rename pun gagal.
;
; AKAR TERBUKTI instalasi pertama (log installer laptop baru 15 Des 2026):
; template Tauri currentUser default $INSTDIR=$LOCALAPPDATA\D-Music dan
; Section Install menjalankan SetOutPath $INSTDIR SEBELUM hook ini, jadi
; $OUTDIR terlanjur folder default itu. Hook lama hanya mengubah $INSTDIR
; ke Programs\D-Music tanpa SetOutPath ulang: exe utama mendarat di
; Local\D-Music\youtube-ringan.exe, CreateDirectory resources membuat
; Programs\D-Music\tools, tetapi File /oname=tools\ffmpeg.exe menulis
; relatif $OUTDIR ke Local\D-Music\tools yang tidak pernah dibuat ->
; "Can't write ...\Local\D-Music\tools\ffmpeg.exe". Di PC upgrade bug
; ini tersembunyi karena registry InstallLocation sudah Programs.
; Perbaikannya di akhir hook ini: SetOutPath "$INSTDIR" sesudah $INSTDIR
; ditetapkan, satu folder konsisten Programs\D-Music, plus
; mainBinaryName=D-Music di tauri.conf.json agar exe bernama D-Music.exe.
; Template menulis tiap resource tepat SATU kali tanpa SetOverwrite
; khusus (default on + AllowSkipFiles on = dialog Abort/Retry/Ignore).
; Pengaman tambahan (bukan akar):
; (1) AllowSkipFiles off -> tidak ada tombol Ignore yang meninggalkan
;     instalasi rusak; hanya Abort/Retry.
; (2) yt-dlp/ffmpeg ditulis bundler sebagai tools\*.bin (lihat
;     tauri.windows.conf.json), lalu POSTINSTALL me-rename ke *.exe
;     dengan retry berjeda untuk pemindaian antivirus + pesan ramah.
; File hook ini di-!include template Tauri di level atas, jadi flag
; compiler ini berlaku untuk seluruh installer.
AllowSkipFiles off

!macro NSIS_HOOK_PREINSTALL
  SetOverwrite on
  Push $R7
  Push $R8
  StrCpy $R8 0
  dm156_unlock_loop:
    ; 1) Aplikasi dulu (termasuk yang sembunyi di tray), terarah path
    ;    folder instalasi saja agar proses pengguna lain tidak ikut mati.
    nsExec::ExecToLog `powershell -NoProfile -ExecutionPolicy Bypass -Command "Get-Process -Name 'D-Music','YouTube Ringan','youtube-ringan' -ErrorAction SilentlyContinue | Where-Object { $$_.Path -and ($$_.Path -like ($$env:LOCALAPPDATA + '\Programs\D-Music\*') -or $$_.Path -like ($$env:LOCALAPPDATA + '\Programs\YouTube Ringan\*') -or $$_.Path -like ($$env:LOCALAPPDATA + '\D-Music\*')) } | Stop-Process -Force -ErrorAction SilentlyContinue"`
    Sleep 600
    ; 2) Baru downloader anaknya. Berurutan, bukan satu snapshot serentak,
    ;    agar ffmpeg yang lahir sesudah snapshot pertama tetap tertutup
    ;    dan aplikasi yang sudah mati tidak bisa melahirkan yang baru.
    nsExec::ExecToLog `powershell -NoProfile -ExecutionPolicy Bypass -Command "Get-Process -Name 'yt-dlp','ffmpeg' -ErrorAction SilentlyContinue | Where-Object { $$_.Path -and ($$_.Path -like ($$env:LOCALAPPDATA + '\Programs\D-Music\*') -or $$_.Path -like ($$env:LOCALAPPDATA + '\Programs\YouTube Ringan\*') -or $$_.Path -like ($$env:LOCALAPPDATA + '\D-Music\*')) } | Stop-Process -Force -ErrorAction SilentlyContinue"`
    Sleep 600
    Delete "$LOCALAPPDATA\Programs\D-Music\D-Music.exe"
    Delete "$LOCALAPPDATA\Programs\D-Music\tools\yt-dlp.exe"
    Delete "$LOCALAPPDATA\Programs\D-Music\tools\ffmpeg.exe"
    ; Exe nama lama + sisa instalasi rusak di folder default Local\D-Music.
    Delete "$LOCALAPPDATA\Programs\D-Music\youtube-ringan.exe"
    Delete "$LOCALAPPDATA\D-Music\youtube-ringan.exe"
    Delete "$LOCALAPPDATA\D-Music\D-Music.exe"
    Delete "$LOCALAPPDATA\D-Music\tools\yt-dlp.exe"
    Delete "$LOCALAPPDATA\D-Music\tools\ffmpeg.exe"
    Delete "$LOCALAPPDATA\D-Music\tools\yt-dlp.bin"
    Delete "$LOCALAPPDATA\D-Music\tools\ffmpeg.bin"
    ; Sisa *.bin percobaan instalasi sebelumnya yang gagal di tengah.
    Delete "$LOCALAPPDATA\Programs\D-Music\tools\yt-dlp.bin"
    Delete "$LOCALAPPDATA\Programs\D-Music\tools\ffmpeg.bin"
    ; Sisa rename upgrade sebelumnya yang prosesnya kini sudah mati.
    Delete "$LOCALAPPDATA\Programs\D-Music\D-Music.exe.old-*"
    Delete "$LOCALAPPDATA\Programs\D-Music\tools\yt-dlp.exe.old-*"
    Delete "$LOCALAPPDATA\Programs\D-Music\tools\ffmpeg.exe.old-*"
    Delete "$LOCALAPPDATA\Programs\D-Music\tools\yt-dlp.bin.old-*"
    Delete "$LOCALAPPDATA\Programs\D-Music\tools\ffmpeg.bin.old-*"
    ${IfNot} ${FileExists} "$LOCALAPPDATA\Programs\D-Music\D-Music.exe"
    ${AndIfNot} ${FileExists} "$LOCALAPPDATA\Programs\D-Music\tools\ffmpeg.exe"
    ${AndIfNot} ${FileExists} "$LOCALAPPDATA\Programs\D-Music\tools\yt-dlp.exe"
    ${AndIfNot} ${FileExists} "$LOCALAPPDATA\Programs\D-Music\tools\ffmpeg.bin"
    ${AndIfNot} ${FileExists} "$LOCALAPPDATA\Programs\D-Music\tools\yt-dlp.bin"
      Goto dm156_unlock_done
    ${EndIf}
    IntOp $R8 $R8 + 1
    ${If} $R8 < 4
      Sleep 500
      Goto dm156_unlock_loop
    ${EndIf}
    ; Fallback anti-dialog-mentah: geser file yang masih terkunci ke
    ; *.old-<n> dengan n dicari sampai nama bebas (tidak menimpa sisa
    ; rename sebelumnya). Path asli jadi kosong untuk ditulis segar.
    ${If} ${FileExists} "$LOCALAPPDATA\Programs\D-Music\D-Music.exe"
      StrCpy $R7 1
      dm156_rn_app:
        ${If} ${FileExists} "$LOCALAPPDATA\Programs\D-Music\D-Music.exe.old-$R7"
          IntOp $R7 $R7 + 1
          ${If} $R7 < 1000
            Goto dm156_rn_app
          ${EndIf}
        ${Else}
          Rename "$LOCALAPPDATA\Programs\D-Music\D-Music.exe" "$LOCALAPPDATA\Programs\D-Music\D-Music.exe.old-$R7"
        ${EndIf}
    ${EndIf}
    ${If} ${FileExists} "$LOCALAPPDATA\Programs\D-Music\tools\yt-dlp.exe"
      StrCpy $R7 1
      dm156_rn_ytdlp:
        ${If} ${FileExists} "$LOCALAPPDATA\Programs\D-Music\tools\yt-dlp.exe.old-$R7"
          IntOp $R7 $R7 + 1
          ${If} $R7 < 1000
            Goto dm156_rn_ytdlp
          ${EndIf}
        ${Else}
          Rename "$LOCALAPPDATA\Programs\D-Music\tools\yt-dlp.exe" "$LOCALAPPDATA\Programs\D-Music\tools\yt-dlp.exe.old-$R7"
        ${EndIf}
    ${EndIf}
    ${If} ${FileExists} "$LOCALAPPDATA\Programs\D-Music\tools\ffmpeg.exe"
      StrCpy $R7 1
      dm156_rn_ffmpeg:
        ${If} ${FileExists} "$LOCALAPPDATA\Programs\D-Music\tools\ffmpeg.exe.old-$R7"
          IntOp $R7 $R7 + 1
          ${If} $R7 < 1000
            Goto dm156_rn_ffmpeg
          ${EndIf}
        ${Else}
          Rename "$LOCALAPPDATA\Programs\D-Music\tools\ffmpeg.exe" "$LOCALAPPDATA\Programs\D-Music\tools\ffmpeg.exe.old-$R7"
        ${EndIf}
    ${EndIf}
    ${If} ${FileExists} "$LOCALAPPDATA\Programs\D-Music\tools\yt-dlp.bin"
      StrCpy $R7 1
      dm156_rn_ytdlp_bin:
        ${If} ${FileExists} "$LOCALAPPDATA\Programs\D-Music\tools\yt-dlp.bin.old-$R7"
          IntOp $R7 $R7 + 1
          ${If} $R7 < 1000
            Goto dm156_rn_ytdlp_bin
          ${EndIf}
        ${Else}
          Rename "$LOCALAPPDATA\Programs\D-Music\tools\yt-dlp.bin" "$LOCALAPPDATA\Programs\D-Music\tools\yt-dlp.bin.old-$R7"
        ${EndIf}
    ${EndIf}
    ${If} ${FileExists} "$LOCALAPPDATA\Programs\D-Music\tools\ffmpeg.bin"
      StrCpy $R7 1
      dm156_rn_ffmpeg_bin:
        ${If} ${FileExists} "$LOCALAPPDATA\Programs\D-Music\tools\ffmpeg.bin.old-$R7"
          IntOp $R7 $R7 + 1
          ${If} $R7 < 1000
            Goto dm156_rn_ffmpeg_bin
          ${EndIf}
        ${Else}
          Rename "$LOCALAPPDATA\Programs\D-Music\tools\ffmpeg.bin" "$LOCALAPPDATA\Programs\D-Music\tools\ffmpeg.bin.old-$R7"
        ${EndIf}
    ${EndIf}
    ; Proses dari file ter-rename namanya tetap D-Music/yt-dlp/ffmpeg dan
    ; path-nya tetap di folder instalasi, jadi tutup sekali lagi berurutan
    ; agar tidak ada yang memulai download baru selama penulisan file.
    nsExec::ExecToLog `powershell -NoProfile -ExecutionPolicy Bypass -Command "Get-Process -Name 'D-Music','YouTube Ringan','youtube-ringan' -ErrorAction SilentlyContinue | Where-Object { $$_.Path -and ($$_.Path -like ($$env:LOCALAPPDATA + '\Programs\D-Music\*') -or $$_.Path -like ($$env:LOCALAPPDATA + '\Programs\YouTube Ringan\*') -or $$_.Path -like ($$env:LOCALAPPDATA + '\D-Music\*')) } | Stop-Process -Force -ErrorAction SilentlyContinue"`
    Sleep 400
    nsExec::ExecToLog `powershell -NoProfile -ExecutionPolicy Bypass -Command "Get-Process -Name 'yt-dlp','ffmpeg' -ErrorAction SilentlyContinue | Where-Object { $$_.Path -and ($$_.Path -like ($$env:LOCALAPPDATA + '\Programs\D-Music\*') -or $$_.Path -like ($$env:LOCALAPPDATA + '\Programs\YouTube Ringan\*') -or $$_.Path -like ($$env:LOCALAPPDATA + '\D-Music\*')) } | Stop-Process -Force -ErrorAction SilentlyContinue"`
    Sleep 400
    Delete "$LOCALAPPDATA\Programs\D-Music\D-Music.exe"
    Delete "$LOCALAPPDATA\Programs\D-Music\tools\yt-dlp.exe"
    Delete "$LOCALAPPDATA\Programs\D-Music\tools\ffmpeg.exe"
    Delete "$LOCALAPPDATA\Programs\D-Music\tools\yt-dlp.bin"
    Delete "$LOCALAPPDATA\Programs\D-Music\tools\ffmpeg.bin"
    Delete "$LOCALAPPDATA\Programs\D-Music\D-Music.exe.old-*"
    Delete "$LOCALAPPDATA\Programs\D-Music\tools\yt-dlp.exe.old-*"
    Delete "$LOCALAPPDATA\Programs\D-Music\tools\ffmpeg.exe.old-*"
    Delete "$LOCALAPPDATA\Programs\D-Music\tools\yt-dlp.bin.old-*"
    Delete "$LOCALAPPDATA\Programs\D-Music\tools\ffmpeg.bin.old-*"
    ${IfNot} ${FileExists} "$LOCALAPPDATA\Programs\D-Music\D-Music.exe"
    ${AndIfNot} ${FileExists} "$LOCALAPPDATA\Programs\D-Music\tools\ffmpeg.exe"
    ${AndIfNot} ${FileExists} "$LOCALAPPDATA\Programs\D-Music\tools\yt-dlp.exe"
    ${AndIfNot} ${FileExists} "$LOCALAPPDATA\Programs\D-Music\tools\ffmpeg.bin"
    ${AndIfNot} ${FileExists} "$LOCALAPPDATA\Programs\D-Music\tools\yt-dlp.bin"
      Goto dm156_unlock_done
    ${EndIf}
    ; Rename pun gagal: baru minta pengguna, dengan pesan ramah.
    MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "File D-Music lama masih dipakai program lain (mungkin download sedang berjalan).$\r$\nTutup D-Music dan tunggu download selesai, lalu klik Retry untuk melanjutkan instalasi." IDRETRY dm156_unlock_retry
    Abort "Instalasi dibatalkan: file lama masih terkunci."
    dm156_unlock_retry:
      StrCpy $R8 0
      Goto dm156_unlock_loop
  dm156_unlock_done:
  Pop $R8
  Pop $R7
  ReadRegStr $R9 HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\YouTubeRingan" "InstallLocation"
  StrCpy $INSTDIR "$LOCALAPPDATA\Programs\D-Music"
  ; WAJIB: template sudah SetOutPath ke $INSTDIR default
  ; ($LOCALAPPDATA\D-Music) sebelum hook ini. Tanpa SetOutPath ulang,
  ; File exe utama + resources menulis relatif $OUTDIR lama sedangkan
  ; CreateDirectory/registry/shortcut memakai $INSTDIR baru -> folder
  ; campur dan tools\ffmpeg gagal ditulis di instalasi pertama.
  SetOutPath "$INSTDIR"
  CreateDirectory "$INSTDIR\tools"
!macroend

!macro NSIS_HOOK_POSTINSTALL
  ; Bundler menulis downloader sebagai tools\*.bin agar penulisan file
  ; besar tidak langsung bernama .exe (target pemindaian/kunci antivirus
  ; di instalasi pertama). Di sini di-rename ke *.exe dengan retry
  ; berjeda 1 detik sampai 15 kali; pesan ramah hanya bila tetap gagal.
  Push $R7
  Push $R8
  StrCpy $R8 0
  dm156_post_rename:
    ${If} ${FileExists} "$INSTDIR\tools\yt-dlp.bin"
      Delete "$INSTDIR\tools\yt-dlp.exe"
      Rename "$INSTDIR\tools\yt-dlp.bin" "$INSTDIR\tools\yt-dlp.exe"
    ${EndIf}
    ${If} ${FileExists} "$INSTDIR\tools\ffmpeg.bin"
      Delete "$INSTDIR\tools\ffmpeg.exe"
      Rename "$INSTDIR\tools\ffmpeg.bin" "$INSTDIR\tools\ffmpeg.exe"
    ${EndIf}
    ${If} ${FileExists} "$INSTDIR\tools\yt-dlp.exe"
    ${AndIf} ${FileExists} "$INSTDIR\tools\ffmpeg.exe"
    ${AndIfNot} ${FileExists} "$INSTDIR\tools\yt-dlp.bin"
    ${AndIfNot} ${FileExists} "$INSTDIR\tools\ffmpeg.bin"
      Goto dm156_post_done
    ${EndIf}
    IntOp $R8 $R8 + 1
    ${If} $R8 < 15
      Sleep 1000
      Goto dm156_post_rename
    ${EndIf}
    ${IfNot} ${FileExists} "$INSTDIR\tools\yt-dlp.bin"
    ${AndIfNot} ${FileExists} "$INSTDIR\tools\ffmpeg.bin"
      ; Payload .bin hilang (mis. dikarantina antivirus): instalasi
      ; tidak lengkap, jangan diam-diam lanjut dengan download rusak.
      MessageBox MB_OK|MB_ICONEXCLAMATION "File downloader D-Music (yt-dlp/ffmpeg) tidak ditemukan sesudah penulisan, kemungkinan dikarantina antivirus.$\r\nIzinkan D-Music di antivirus, lalu jalankan installer ini lagi."
      Abort "Instalasi tidak lengkap: file downloader hilang."
    ${EndIf}
    MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "File downloader D-Music (yt-dlp/ffmpeg) masih dipindai/dikunci antivirus.$\r\nTunggu beberapa detik, lalu klik Retry. Bila berulang, izinkan folder $INSTDIR di antivirus." IDRETRY dm156_post_retry
    Abort "Instalasi dibatalkan: file downloader masih terkunci antivirus."
    dm156_post_retry:
      StrCpy $R8 0
      Goto dm156_post_rename
  dm156_post_done:
  Pop $R8
  Pop $R7
  ; Bersihkan sisa rename fallback preinstall (*.old-*). Bila proses lama
  ; ternyata masih hidup, Delete gagal diam-diam dan sisa dibersihkan
  ; pada upgrade/uninstall berikutnya — tidak menghalangi instalasi ini.
  Delete "$INSTDIR\D-Music.exe.old-*"
  Delete "$INSTDIR\tools\yt-dlp.exe.old-*"
  Delete "$INSTDIR\tools\ffmpeg.exe.old-*"
  Delete "$INSTDIR\tools\yt-dlp.bin.old-*"
  Delete "$INSTDIR\tools\ffmpeg.bin.old-*"
  Delete "$LOCALAPPDATA\Programs\D-Music\D-Music.exe.old-*"
  Delete "$LOCALAPPDATA\Programs\D-Music\tools\yt-dlp.exe.old-*"
  Delete "$LOCALAPPDATA\Programs\D-Music\tools\ffmpeg.exe.old-*"
  Delete "$LOCALAPPDATA\Programs\D-Music\tools\yt-dlp.bin.old-*"
  Delete "$LOCALAPPDATA\Programs\D-Music\tools\ffmpeg.bin.old-*"
  WriteRegStr HKCU "Software\Classes\d-music" "" "URL:D-Music Protocol"
  WriteRegStr HKCU "Software\Classes\d-music" "URL Protocol" ""
  WriteRegStr HKCU "Software\Classes\d-music\DefaultIcon" "" "$INSTDIR\D-Music.exe,0"
  WriteRegStr HKCU "Software\Classes\d-music\shell\open\command" "" '"$INSTDIR\D-Music.exe" "%1"'
  Delete "$SMPROGRAMS\YouTube Ringan\YouTube Ringan.lnk"
  Delete "$SMPROGRAMS\YouTube Ringan\D-Music.lnk"
  RMDir "$SMPROGRAMS\YouTube Ringan"
  Delete "$DESKTOP\YouTube Ringan.lnk"
  ${If} $R9 != ""
  ${AndIf} $R9 != $INSTDIR
    ${If} $R9 == "$LOCALAPPDATA\Programs\YouTube Ringan"
      RMDir /r "$R9"
    ${Else}
      Delete "$R9\D-Music.exe"
      Delete "$R9\YouTube Ringan.exe"
      Delete "$R9\youtube-ringan.exe"
      Delete "$R9\tools\yt-dlp.exe"
      Delete "$R9\tools\ffmpeg.exe"
      RMDir "$R9\tools"
      Delete "$R9\Uninstall.exe"
      RMDir "$R9"
    ${EndIf}
  ${EndIf}
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\YouTubeRingan"
  ; Bersihkan sisa instalasi rusak folder default Local\D-Music dan exe
  ; nama lama, agar tidak numpuk dua folder. RMDir non-rekursif: hanya
  ; terhapus bila kosong sesudah file dikenal dihapus.
  Delete "$INSTDIR\youtube-ringan.exe"
  Delete "$LOCALAPPDATA\D-Music\youtube-ringan.exe"
  Delete "$LOCALAPPDATA\D-Music\D-Music.exe"
  Delete "$LOCALAPPDATA\D-Music\uninstall.exe"
  Delete "$LOCALAPPDATA\D-Music\tools\yt-dlp.exe"
  Delete "$LOCALAPPDATA\D-Music\tools\ffmpeg.exe"
  Delete "$LOCALAPPDATA\D-Music\tools\yt-dlp.bin"
  Delete "$LOCALAPPDATA\D-Music\tools\ffmpeg.bin"
  RMDir "$LOCALAPPDATA\D-Music\tools"
  RMDir "$LOCALAPPDATA\D-Music"
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  ; Berurutan seperti preinstall: aplikasi dulu, baru downloader anaknya.
  nsExec::ExecToLog `powershell -NoProfile -ExecutionPolicy Bypass -Command "Get-Process -Name 'D-Music','YouTube Ringan','youtube-ringan' -ErrorAction SilentlyContinue | Where-Object { $$_.Path -and ($$_.Path -like ($$env:LOCALAPPDATA + '\Programs\D-Music\*') -or $$_.Path -like ($$env:LOCALAPPDATA + '\Programs\YouTube Ringan\*') -or $$_.Path -like ($$env:LOCALAPPDATA + '\D-Music\*')) } | Stop-Process -Force -ErrorAction SilentlyContinue"`
  Sleep 600
  nsExec::ExecToLog `powershell -NoProfile -ExecutionPolicy Bypass -Command "Get-Process -Name 'yt-dlp','ffmpeg' -ErrorAction SilentlyContinue | Where-Object { $$_.Path -and ($$_.Path -like ($$env:LOCALAPPDATA + '\Programs\D-Music\*') -or $$_.Path -like ($$env:LOCALAPPDATA + '\Programs\YouTube Ringan\*') -or $$_.Path -like ($$env:LOCALAPPDATA + '\D-Music\*')) } | Stop-Process -Force -ErrorAction SilentlyContinue"`
  Sleep 600
  Delete "$INSTDIR\tools\yt-dlp.exe"
  Delete "$INSTDIR\tools\ffmpeg.exe"
  Delete "$INSTDIR\tools\yt-dlp.bin"
  Delete "$INSTDIR\tools\ffmpeg.bin"
  Delete "$INSTDIR\D-Music.exe.old-*"
  Delete "$INSTDIR\tools\yt-dlp.exe.old-*"
  Delete "$INSTDIR\tools\ffmpeg.exe.old-*"
  Delete "$INSTDIR\tools\yt-dlp.bin.old-*"
  Delete "$INSTDIR\tools\ffmpeg.bin.old-*"
  Delete "$LOCALAPPDATA\Programs\D-Music\D-Music.exe.old-*"
  Delete "$LOCALAPPDATA\Programs\D-Music\tools\yt-dlp.exe.old-*"
  Delete "$LOCALAPPDATA\Programs\D-Music\tools\ffmpeg.exe.old-*"
  DeleteRegKey HKCU "Software\Classes\d-music"
  Delete "$SMPROGRAMS\YouTube Ringan\YouTube Ringan.lnk"
  RMDir "$SMPROGRAMS\YouTube Ringan"
  Delete "$DESKTOP\YouTube Ringan.lnk"
!macroend
