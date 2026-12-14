!macro NSIS_HOOK_PREINSTALL
  nsExec::ExecToLog 'taskkill /IM "D-Music.exe" /F'
  nsExec::ExecToLog 'taskkill /IM "YouTube Ringan.exe" /F'
  nsExec::ExecToLog 'taskkill /IM "youtube-ringan.exe" /F'
  Sleep 600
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
  DeleteRegKey HKCU "Software\Classes\d-music"
  Delete "$SMPROGRAMS\YouTube Ringan\YouTube Ringan.lnk"
  RMDir "$SMPROGRAMS\YouTube Ringan"
  Delete "$DESKTOP\YouTube Ringan.lnk"
!macroend
