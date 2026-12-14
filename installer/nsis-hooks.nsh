; Hook NSIS bundler Tauri: folder install D-Music, migrasi folder lama
; YouTube Ringan, dan registrasi deep link d-music://.
!macro NSIS_HOOK_PREINSTALL
  ; Tutup aplikasi + yt-dlp/ffmpeg lama yang mengunci file, terarah path
  ; folder instalasi saja agar ffmpeg pengguna lain tidak ikut mati.
  StrCpy $R8 0
  dm_unlock_loop:
    nsExec::ExecToLog `powershell -NoProfile -ExecutionPolicy Bypass -Command "Get-Process -Name 'D-Music','YouTube Ringan','youtube-ringan','yt-dlp','ffmpeg' -ErrorAction SilentlyContinue | Where-Object { $$_.Path -and ($$_.Path -like ($$env:LOCALAPPDATA + '\Programs\D-Music\*') -or $$_.Path -like ($$env:LOCALAPPDATA + '\Programs\YouTube Ringan\*')) } | Stop-Process -Force -ErrorAction SilentlyContinue"`
    Sleep 800
    Delete "$LOCALAPPDATA\Programs\D-Music\D-Music.exe"
    Delete "$LOCALAPPDATA\Programs\D-Music\tools\yt-dlp.exe"
    Delete "$LOCALAPPDATA\Programs\D-Music\tools\ffmpeg.exe"
    ${IfNot} ${FileExists} "$LOCALAPPDATA\Programs\D-Music\tools\ffmpeg.exe"
    ${AndIfNot} ${FileExists} "$LOCALAPPDATA\Programs\D-Music\tools\yt-dlp.exe"
      Goto dm_unlock_done
    ${EndIf}
    IntOp $R8 $R8 + 1
    ${If} $R8 < 4
      Sleep 700
      Goto dm_unlock_loop
    ${EndIf}
    MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "File D-Music lama masih dipakai program lain (mungkin download sedang berjalan).$\r$\nTutup D-Music dan tunggu download selesai, lalu klik Retry untuk melanjutkan instalasi." IDRETRY dm_unlock_retry
    Abort "Instalasi dibatalkan: file lama masih terkunci."
    dm_unlock_retry:
      StrCpy $R8 0
      Goto dm_unlock_loop
  dm_unlock_done:
  ReadRegStr $R9 HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\YouTubeRingan" "InstallLocation"
  StrCpy $INSTDIR "$LOCALAPPDATA\Programs\D-Music"
!macroend

!macro NSIS_HOOK_POSTINSTALL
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
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  nsExec::ExecToLog `powershell -NoProfile -ExecutionPolicy Bypass -Command "Get-Process -Name 'D-Music','YouTube Ringan','youtube-ringan','yt-dlp','ffmpeg' -ErrorAction SilentlyContinue | Where-Object { $$_.Path -and ($$_.Path -like ($$env:LOCALAPPDATA + '\Programs\D-Music\*') -or $$_.Path -like ($$env:LOCALAPPDATA + '\Programs\YouTube Ringan\*')) } | Stop-Process -Force -ErrorAction SilentlyContinue"`
  Sleep 800
  DeleteRegKey HKCU "Software\Classes\d-music"
  Delete "$SMPROGRAMS\YouTube Ringan\YouTube Ringan.lnk"
  RMDir "$SMPROGRAMS\YouTube Ringan"
  Delete "$DESKTOP\YouTube Ringan.lnk"
!macroend
