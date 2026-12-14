const fs = require('fs');
const path = require('path');
const bin = path.join(__dirname, '..', 'src-tauri', 'binaries', 'etiqueta-backend-x86_64-pc-windows-msvc.exe');
if (!fs.existsSync(bin)) { console.error('FALTA el backend:', bin); process.exit(1); }
const mb = fs.statSync(bin).size / 1024 / 1024;
console.log('backend size:', mb.toFixed(2), 'MB');
if (mb < 20) { console.error('ERROR: backend < 20 MB, parece onedir/stale. Recompila con PyInstaller onefile.'); process.exit(1); }
