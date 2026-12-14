!macro NSIS_HOOK_PREINSTALL
  ; Verificar Visual C++ Redistributable (msvcp140.dll)
  IfFileExists "$SYSDIR\msvcp140.dll" vc_ok
    MessageBox MB_OK|MB_ICONEXCLAMATION "Falta el Visual C++ Redistributable (msvcp140.dll).$\n$\nSe abrira la pagina de descarga. Descargalo, instalalo y vuelve a ejecutar este instalador.$\n$\nTambien se incluye vc_redist.x64.exe en la carpeta de instalacion."
    ExecShell "open" "https://aka.ms/vs/17/release/vc_redist.x64.exe"
    Abort
  vc_ok:
!macroend
