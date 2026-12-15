; D-Music — installer NSIS (per-user, tanpa admin)
Unicode True
!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "WordFunc.nsh"

!define APPNAME "D-Music"
!define APPVERSION "1.5.6"
!define EXENAME "D-Music.exe"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\D-Music"
!define OLD_UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\YouTubeRingan"
!define PROTOCOL_KEY "Software\Classes\d-music"

Name "${APPNAME} ${APPVERSION}"
OutFile "D-Music-Setup-${APPVERSION}.exe"
InstallDir "$LOCALAPPDATA\Programs\D-Music"
RequestExecutionLevel user
SetCompressor /SOLID lzma
; Tanpa tombol Ignore: file yang gagal ditulis tidak boleh dilewati
; diam-diam (instalasi rusak). Hanya Abort/Retry.
AllowSkipFiles off
VIProductVersion "1.5.6.0"
VIAddVersionKey "ProductName" "${APPNAME}"
VIAddVersionKey "FileVersion" "${APPVERSION}"
VIAddVersionKey "CompanyName" "Dimz"

!define MUI_ICON "..\src-tauri\icons\icon.ico"
!define MUI_UNICON "..\src-tauri\icons\icon.ico"
!define MUI_ABORTWARNING

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\${EXENAME}"
!define MUI_FINISHPAGE_RUN_TEXT "Buka D-Music sekarang"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Indonesian"


; Deteksi versi terpasang: upgrade / reinstall versi sama / downgrade.
Var OldInstallDir

Function .onInit
  StrCpy $INSTDIR "$LOCALAPPDATA\Programs\D-Music"
  ReadRegStr $OldInstallDir HKCU "${OLD_UNINSTALL_KEY}" "InstallLocation"
  ${If} $OldInstallDir == ""
    ReadRegStr $OldInstallDir HKCU "${UNINSTALL_KEY}" "InstallLocation"
  ${EndIf}
  ReadRegStr $0 HKCU "${UNINSTALL_KEY}" "DisplayVersion"
  ${If} $0 == ""
    ReadRegStr $0 HKCU "${OLD_UNINSTALL_KEY}" "DisplayVersion"
  ${EndIf}
  ${If} $0 == ""
    Return
  ${EndIf}
  ${VersionCompare} $0 "${APPVERSION}" $1
  ${If} $1 == 2
    ; terpasang lebih lama -> upgrade
    MessageBox MB_OK|MB_ICONINFORMATION "D-Music $0 terpasang di komputer ini.$\r$\nInstaller ini akan memperbaruinya ke versi ${APPVERSION} di folder $LOCALAPPDATA\Programs\D-Music." /SD IDOK
  ${ElseIf} $1 == 0
    MessageBox MB_YESNO|MB_ICONQUESTION "D-Music ${APPVERSION} sudah terpasang.$\r$\nPasang ulang (repair) versi yang sama?" /SD IDYES IDYES +2
    Abort
  ${ElseIf} $1 == 1
    ; terpasang lebih baru -> downgrade
    MessageBox MB_YESNO|MB_ICONEXCLAMATION "Versi terpasang ($0) lebih baru dari installer ini (${APPVERSION}).$\r$\nLanjut menurunkan versi (downgrade)?" /SD IDNO IDYES +2
    Abort
  ${EndIf}
FunctionEnd


; Tutup proses lama yang mengunci file instalasi BERURUTAN: aplikasi dulu
; sampai mati, baru yt-dlp/ffmpeg anaknya (satu snapshot serentak bisa
; melewatkan ffmpeg yang lahir sesudahnya, dan aplikasi tray yang selamat
; bisa memulai download lagi). Terarah path folder instalasi saja
; (D-Music / YouTube Ringan di Programs), ffmpeg milik pengguna di tempat
; lain tidak disentuh.
Function KillInstallProcesses
  nsExec::ExecToLog `powershell -NoProfile -ExecutionPolicy Bypass -Command "Get-Process -Name 'D-Music','YouTube Ringan','youtube-ringan' -ErrorAction SilentlyContinue | Where-Object { $$_.Path -and ($$_.Path -like ($$env:LOCALAPPDATA + '\Programs\D-Music\*') -or $$_.Path -like ($$env:LOCALAPPDATA + '\Programs\YouTube Ringan\*') -or $$_.Path -like ($$env:LOCALAPPDATA + '\D-Music\*')) } | Stop-Process -Force -ErrorAction SilentlyContinue"`
  Sleep 600
  nsExec::ExecToLog `powershell -NoProfile -ExecutionPolicy Bypass -Command "Get-Process -Name 'yt-dlp','ffmpeg' -ErrorAction SilentlyContinue | Where-Object { $$_.Path -and ($$_.Path -like ($$env:LOCALAPPDATA + '\Programs\D-Music\*') -or $$_.Path -like ($$env:LOCALAPPDATA + '\Programs\YouTube Ringan\*') -or $$_.Path -like ($$env:LOCALAPPDATA + '\D-Music\*')) } | Stop-Process -Force -ErrorAction SilentlyContinue"`
  Sleep 600
FunctionEnd

; Pastikan ketiga exe lama (termasuk D-Music.exe) terhapus/tidak terkunci
; sebelum File menulis, agar dialog mentah NSIS "Error opening file for
; writing ... Abort/Retry/Ignore" tidak muncul. Loop tutup+hapus; bila
; masih terkunci, file digeser Rename ke *.old-<n> nama bebas (Windows
; mengizinkan rename exe berjalan) sehingga File menulis segar; sisa
; *.old-* dibersihkan sesudah penulisan. Pesan ramah Retry/Cancel hanya
; bila rename pun gagal.
Function EnsureFilesUnlocked
  StrCpy $2 0
  unlock_loop:
    Call KillInstallProcesses
    Delete "$INSTDIR\${EXENAME}"
    Delete "$INSTDIR\tools\yt-dlp.exe"
    Delete "$INSTDIR\tools\ffmpeg.exe"
    Delete "$INSTDIR\tools\yt-dlp.bin"
    Delete "$INSTDIR\tools\ffmpeg.bin"
    Delete "$INSTDIR\${EXENAME}.old-*"
    Delete "$INSTDIR\tools\yt-dlp.exe.old-*"
    Delete "$INSTDIR\tools\ffmpeg.exe.old-*"
    Delete "$INSTDIR\tools\yt-dlp.bin.old-*"
    Delete "$INSTDIR\tools\ffmpeg.bin.old-*"
    ${IfNot} ${FileExists} "$INSTDIR\${EXENAME}"
    ${AndIfNot} ${FileExists} "$INSTDIR\tools\ffmpeg.exe"
    ${AndIfNot} ${FileExists} "$INSTDIR\tools\yt-dlp.exe"
    ${AndIfNot} ${FileExists} "$INSTDIR\tools\ffmpeg.bin"
    ${AndIfNot} ${FileExists} "$INSTDIR\tools\yt-dlp.bin"
      Return
    ${EndIf}
    IntOp $2 $2 + 1
    ${If} $2 < 4
      Sleep 500
      Goto unlock_loop
    ${EndIf}
    ${If} ${FileExists} "$INSTDIR\${EXENAME}"
      StrCpy $3 1
      rn_app:
        ${If} ${FileExists} "$INSTDIR\${EXENAME}.old-$3"
          IntOp $3 $3 + 1
          ${If} $3 < 1000
            Goto rn_app
          ${EndIf}
        ${Else}
          Rename "$INSTDIR\${EXENAME}" "$INSTDIR\${EXENAME}.old-$3"
        ${EndIf}
    ${EndIf}
    ${If} ${FileExists} "$INSTDIR\tools\yt-dlp.exe"
      StrCpy $3 1
      rn_ytdlp:
        ${If} ${FileExists} "$INSTDIR\tools\yt-dlp.exe.old-$3"
          IntOp $3 $3 + 1
          ${If} $3 < 1000
            Goto rn_ytdlp
          ${EndIf}
        ${Else}
          Rename "$INSTDIR\tools\yt-dlp.exe" "$INSTDIR\tools\yt-dlp.exe.old-$3"
        ${EndIf}
    ${EndIf}
    ${If} ${FileExists} "$INSTDIR\tools\ffmpeg.exe"
      StrCpy $3 1
      rn_ffmpeg:
        ${If} ${FileExists} "$INSTDIR\tools\ffmpeg.exe.old-$3"
          IntOp $3 $3 + 1
          ${If} $3 < 1000
            Goto rn_ffmpeg
          ${EndIf}
        ${Else}
          Rename "$INSTDIR\tools\ffmpeg.exe" "$INSTDIR\tools\ffmpeg.exe.old-$3"
        ${EndIf}
    ${EndIf}
    ${If} ${FileExists} "$INSTDIR\tools\yt-dlp.bin"
      StrCpy $3 1
      rn_ytdlp_bin:
        ${If} ${FileExists} "$INSTDIR\tools\yt-dlp.bin.old-$3"
          IntOp $3 $3 + 1
          ${If} $3 < 1000
            Goto rn_ytdlp_bin
          ${EndIf}
        ${Else}
          Rename "$INSTDIR\tools\yt-dlp.bin" "$INSTDIR\tools\yt-dlp.bin.old-$3"
        ${EndIf}
    ${EndIf}
    ${If} ${FileExists} "$INSTDIR\tools\ffmpeg.bin"
      StrCpy $3 1
      rn_ffmpeg_bin:
        ${If} ${FileExists} "$INSTDIR\tools\ffmpeg.bin.old-$3"
          IntOp $3 $3 + 1
          ${If} $3 < 1000
            Goto rn_ffmpeg_bin
          ${EndIf}
        ${Else}
          Rename "$INSTDIR\tools\ffmpeg.bin" "$INSTDIR\tools\ffmpeg.bin.old-$3"
        ${EndIf}
    ${EndIf}
    ; Proses dari file ter-rename ditutup sekali lagi berurutan agar tidak
    ; memulai download baru selama penulisan file.
    Call KillInstallProcesses
    Delete "$INSTDIR\${EXENAME}"
    Delete "$INSTDIR\tools\yt-dlp.exe"
    Delete "$INSTDIR\tools\ffmpeg.exe"
    Delete "$INSTDIR\tools\yt-dlp.bin"
    Delete "$INSTDIR\tools\ffmpeg.bin"
    Delete "$INSTDIR\${EXENAME}.old-*"
    Delete "$INSTDIR\tools\yt-dlp.exe.old-*"
    Delete "$INSTDIR\tools\ffmpeg.exe.old-*"
    Delete "$INSTDIR\tools\yt-dlp.bin.old-*"
    Delete "$INSTDIR\tools\ffmpeg.bin.old-*"
    ${IfNot} ${FileExists} "$INSTDIR\${EXENAME}"
    ${AndIfNot} ${FileExists} "$INSTDIR\tools\ffmpeg.exe"
    ${AndIfNot} ${FileExists} "$INSTDIR\tools\yt-dlp.exe"
    ${AndIfNot} ${FileExists} "$INSTDIR\tools\ffmpeg.bin"
    ${AndIfNot} ${FileExists} "$INSTDIR\tools\yt-dlp.bin"
      Return
    ${EndIf}
    MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "File D-Music lama masih dipakai program lain (mungkin download sedang berjalan).$\r$\nTutup D-Music dan tunggu download selesai, lalu klik Retry untuk melanjutkan instalasi." IDRETRY unlock_retry
    Abort "Instalasi dibatalkan: file lama masih terkunci."
    unlock_retry:
      StrCpy $2 0
      Goto unlock_loop
FunctionEnd

; Downloader ditulis sebagai tools\*.bin (bukan langsung .exe) agar
; penulisan file besar di instalasi pertama tidak jadi target kunci
; pemindaian antivirus; di sini di-rename ke *.exe dengan retry berjeda.
Function RenameToolsWithRetry
  StrCpy $2 0
  post_rename:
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
      Return
    ${EndIf}
    IntOp $2 $2 + 1
    ${If} $2 < 15
      Sleep 1000
      Goto post_rename
    ${EndIf}
    ${IfNot} ${FileExists} "$INSTDIR\tools\yt-dlp.bin"
    ${AndIfNot} ${FileExists} "$INSTDIR\tools\ffmpeg.bin"
      MessageBox MB_OK|MB_ICONEXCLAMATION "File downloader D-Music (yt-dlp/ffmpeg) tidak ditemukan sesudah penulisan, kemungkinan dikarantina antivirus.$\r\nIzinkan D-Music di antivirus, lalu jalankan installer ini lagi."
      Abort "Instalasi tidak lengkap: file downloader hilang."
    ${EndIf}
    MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "File downloader D-Music (yt-dlp/ffmpeg) masih dipindai/dikunci antivirus.$\r\nTunggu beberapa detik, lalu klik Retry. Bila berulang, izinkan folder $INSTDIR di antivirus." IDRETRY post_retry
    Abort "Instalasi dibatalkan: file downloader masih terkunci antivirus."
    post_retry:
      StrCpy $2 0
      Goto post_rename
FunctionEnd

Section "Install"
  ; Upgrade di tempat: tutup versi lama yang sedang jalan (termasuk yang
  ; sembunyi di tray) supaya file-nya tidak terkunci, lalu timpa file lama.
  ; Folder, shortcut, dan entri uninstall yang sama dipakai ulang, jadi
  ; tidak ada duplikat/numpuk.
  DetailPrint "Menutup D-Music versi lama bila sedang berjalan..."
  Call EnsureFilesUnlocked
  SetOverwrite on

  SetOutPath "$INSTDIR"
  Delete "$INSTDIR\${EXENAME}"
  Delete "$INSTDIR\YouTube Ringan.exe"
  Delete "$INSTDIR\tools\yt-dlp.exe"
  Delete "$INSTDIR\tools\ffmpeg.exe"
  RMDir "$INSTDIR\tools"
  Delete "$INSTDIR\youtube-ringan.exe"
  Delete "$INSTDIR\icon.ico"
  File "/oname=${EXENAME}" "..\src-tauri\target\x86_64-pc-windows-msvc\release\D-Music.exe"
  ; Downloader: yt-dlp + ffmpeg terbundel di folder tools, ditulis
  ; sebagai *.bin lalu di-rename ke *.exe (retry antivirus di atas).
  SetOutPath "$INSTDIR\tools"
  File "/oname=yt-dlp.bin" "..\tools\yt-dlp.exe"
  File "/oname=ffmpeg.bin" "..\tools\ffmpeg.exe"
  SetOutPath "$INSTDIR"
  Call RenameToolsWithRetry
  Delete "$INSTDIR\${EXENAME}.old-*"
  Delete "$INSTDIR\tools\yt-dlp.exe.old-*"
  Delete "$INSTDIR\tools\ffmpeg.exe.old-*"
  Delete "$INSTDIR\tools\yt-dlp.bin.old-*"
  Delete "$INSTDIR\tools\ffmpeg.bin.old-*"

  ; WebView2 Runtime: pasang bootstrapper resmi Microsoft bila belum ada
  ReadRegStr $0 HKLM "SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  ${If} $0 == ""
    DetailPrint "Memasang Microsoft Edge WebView2 Runtime..."
    NSISdl::download "https://go.microsoft.com/fwlink/p/?LinkId=2124703" "$TEMP\MicrosoftEdgeWebview2Setup.exe"
    Pop $1
    ${If} $1 == "success"
      ExecWait '"$TEMP\MicrosoftEdgeWebview2Setup.exe" /silent /install'
    ${EndIf}
  ${EndIf}

  ; Deep link d-music://playlist/<kode> membuka aplikasi ini.
  WriteRegStr HKCU "${PROTOCOL_KEY}" "" "URL:D-Music Protocol"
  WriteRegStr HKCU "${PROTOCOL_KEY}" "URL Protocol" ""
  WriteRegStr HKCU "${PROTOCOL_KEY}\DefaultIcon" "" "$INSTDIR\${EXENAME},0"
  WriteRegStr HKCU "${PROTOCOL_KEY}\shell\open\command" "" '"$INSTDIR\${EXENAME}" "%1"'

  ; Migrasi dari folder lama YouTube Ringan: hapus shortcut + folder lama
  ; agar tidak ada dua instalasi. Hanya folder persis di Programs yang
  ; dibersihkan rekursif; lokasi lain hanya file dikenal yang dihapus.
  Delete "$SMPROGRAMS\YouTube Ringan\YouTube Ringan.lnk"
  Delete "$SMPROGRAMS\YouTube Ringan\D-Music.lnk"
  RMDir "$SMPROGRAMS\YouTube Ringan"
  Delete "$DESKTOP\YouTube Ringan.lnk"
  ${If} $OldInstallDir != ""
  ${AndIf} $OldInstallDir != $INSTDIR
    DetailPrint "Memindahkan instalasi lama dari $OldInstallDir ..."
    ${If} $OldInstallDir == "$LOCALAPPDATA\Programs\YouTube Ringan"
      RMDir /r "$OldInstallDir"
    ${Else}
      Delete "$OldInstallDir\${EXENAME}"
      Delete "$OldInstallDir\YouTube Ringan.exe"
      Delete "$OldInstallDir\youtube-ringan.exe"
      Delete "$OldInstallDir\tools\yt-dlp.exe"
      Delete "$OldInstallDir\tools\ffmpeg.exe"
      RMDir "$OldInstallDir\tools"
      Delete "$OldInstallDir\Uninstall.exe"
      RMDir "$OldInstallDir"
    ${EndIf}
  ${EndIf}
  DeleteRegKey HKCU "${OLD_UNINSTALL_KEY}"

  CreateDirectory "$SMPROGRAMS\${APPNAME}"
  CreateShortcut "$SMPROGRAMS\${APPNAME}\${APPNAME}.lnk" "$INSTDIR\${EXENAME}" ""
  CreateShortcut "$DESKTOP\${APPNAME}.lnk" "$INSTDIR\${EXENAME}" ""

  WriteUninstaller "$INSTDIR\Uninstall.exe"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "${APPNAME}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${APPVERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "Dimz"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\${EXENAME}"
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
SectionEnd


Function un.KillInstallProcesses
  nsExec::ExecToLog `powershell -NoProfile -ExecutionPolicy Bypass -Command "Get-Process -Name 'D-Music','YouTube Ringan','youtube-ringan' -ErrorAction SilentlyContinue | Where-Object { $$_.Path -and ($$_.Path -like ($$env:LOCALAPPDATA + '\Programs\D-Music\*') -or $$_.Path -like ($$env:LOCALAPPDATA + '\Programs\YouTube Ringan\*') -or $$_.Path -like ($$env:LOCALAPPDATA + '\D-Music\*')) } | Stop-Process -Force -ErrorAction SilentlyContinue"`
  Sleep 600
  nsExec::ExecToLog `powershell -NoProfile -ExecutionPolicy Bypass -Command "Get-Process -Name 'yt-dlp','ffmpeg' -ErrorAction SilentlyContinue | Where-Object { $$_.Path -and ($$_.Path -like ($$env:LOCALAPPDATA + '\Programs\D-Music\*') -or $$_.Path -like ($$env:LOCALAPPDATA + '\Programs\YouTube Ringan\*') -or $$_.Path -like ($$env:LOCALAPPDATA + '\D-Music\*')) } | Stop-Process -Force -ErrorAction SilentlyContinue"`
  Sleep 600
FunctionEnd

Section "Uninstall"
  Call un.KillInstallProcesses
  Delete "$SMPROGRAMS\${APPNAME}\${APPNAME}.lnk"
  RMDir "$SMPROGRAMS\${APPNAME}"
  Delete "$DESKTOP\${APPNAME}.lnk"
  Delete "$INSTDIR\${EXENAME}"
  Delete "$INSTDIR\tools\yt-dlp.exe"
  Delete "$INSTDIR\tools\ffmpeg.exe"
  Delete "$INSTDIR\tools\yt-dlp.bin"
  Delete "$INSTDIR\tools\ffmpeg.bin"
  Delete "$INSTDIR\${EXENAME}.old-*"
  Delete "$INSTDIR\tools\yt-dlp.exe.old-*"
  Delete "$INSTDIR\tools\ffmpeg.exe.old-*"
  Delete "$INSTDIR\tools\yt-dlp.bin.old-*"
  Delete "$INSTDIR\tools\ffmpeg.bin.old-*"
  RMDir "$INSTDIR\tools"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${UNINSTALL_KEY}"
  DeleteRegKey HKCU "${OLD_UNINSTALL_KEY}"
  DeleteRegKey HKCU "${PROTOCOL_KEY}"
  Delete "$SMPROGRAMS\YouTube Ringan\YouTube Ringan.lnk"
  RMDir "$SMPROGRAMS\YouTube Ringan"
  Delete "$DESKTOP\YouTube Ringan.lnk"
SectionEnd
