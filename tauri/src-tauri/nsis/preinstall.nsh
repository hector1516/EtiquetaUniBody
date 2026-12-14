!macro NSIS_HOOK_PREINSTALL
  ; Verificar Visual C++ Redistributable (msvcp140.dll)
  IfFileExists "$SYSDIR\\msvcp140.dll" vc_ok
    StrCpy $R0 "1"
    Goto vc_done
  vc_ok:
    StrCpy $R0 "0"
  vc_done:
!macroend

!macro NSIS_HOOK_POSTINSTALL
  StrCmp $R0 "1" 0 vc_skip
    ; Instalar el VC++ Redistributable bundleado en silencio
    IfFileExists "$INSTDIR\\resources\\vc_redist.x64.exe" vc_file_ok
      ExecShell "open" "https://aka.ms/vs/17/release/vc_redist.x64.exe"
      Goto vc_skip
    vc_file_ok:
      ExecWait '"$INSTDIR\\resources\\vc_redist.x64.exe" /install /quiet /norestart' $R1
      IfFileExists "$SYSDIR\\msvcp140.dll" vc_ok2
        MessageBox MB_OK|MB_ICONEXCLAMATION "No se pudo instalar el Visual C++ Redistributable automaticamente. Instalalo manualmente desde https://aka.ms/vs/17/release/vc_redist.x64.exe"
      vc_ok2:
  vc_skip:
!macroend
