# Diagnostico EtiquetaUniBody - ejecutar en la PC de planta
# Uso: click derecho -> Ejecutar con PowerShell
$ErrorActionPreference = "SilentlyContinue"
$out = Join-Path $env:USERPROFILE "Desktop\diagnostico-etiqueta.txt"
function W($t) { $t | Tee-Object -FilePath $out -Append }

W "=== DIAGNOSTICO ETIQUETAUNIBODY ==="
W "Fecha: $(Get-Date)"
W "Windows: $([Environment]::OSVersion.VersionString)"
W "Usuario: $env:USERNAME"

W "`n=== 1. CARPETA DE INSTALACION ==="
$inst = Join-Path $env:LOCALAPPDATA "EtiquetaUniBody"
if (Test-Path $inst) {
    Get-ChildItem $inst -Recurse -File | Where-Object { $_.Extension -in ".exe",".dll" } | ForEach-Object {
        W ("{0,-70} {1,8:N2} MB" -f $_.FullName, ($_.Length/1MB))
    }
    $exe = Join-Path $inst "etiquetaunibody.exe"
    if (Test-Path $exe) { W "Version app: $((Get-Item $exe).VersionInfo.FileVersion)" }
} else { W "NO EXISTE $inst" }

W "`n=== 2. PROCESOS ==="
$p1 = Get-Process etiquetaunibody -ErrorAction SilentlyContinue
$p2 = Get-Process etiqueta-backend -ErrorAction SilentlyContinue
W "etiquetaunibody: $(if($p1){"PID $($p1.Id -join ',')"}else{'NO corriendo'})"
W "etiqueta-backend: $(if($p2){"PID $($p2.Id -join ',')"}else{'NO corriendo'})"

W "`n=== 3. PUERTO 8000 ==="
$conn = Get-NetTCPConnection -LocalPort 8000 -State Listen -ErrorAction SilentlyContinue
if ($conn) { W "ESCUCHANDO pid=$($conn.OwningProcess -join ',')" } else { W "NADIE ESCUCHA en 8000" }

W "`n=== 4. PRUEBA HTTP ==="
try {
    $r = Invoke-WebRequest -Uri "http://127.0.0.1:8000/health" -UseBasicParsing -TimeoutSec 5
    W "HEALTH OK: $($r.Content)"
} catch { W "HEALTH FAIL: $($_.Exception.Message)" }

W "`n=== 5. LOGS ==="
$logs = Join-Path $env:APPDATA "EtiquetaUniBody"
W "Carpeta logs existe: $(Test-Path $logs)"
foreach ($f in @("app.log","backend_stdout.log")) {
    $p = Join-Path $logs $f
    W "`n--- $f ---"
    if (Test-Path $p) { Get-Content $p -Tail 60 | ForEach-Object { W $_ } } else { W "NO EXISTE" }
}

W "`n=== 6. VISUAL C++ ==="
W "msvcp140.dll: $(Test-Path "$env:WINDIR\System32\msvcp140.dll")"
W "vcruntime140.dll: $(Test-Path "$env:WINDIR\System32\vcruntime140.dll")"

W "`n=== FIN ==="
Write-Host "`nGuardado en: $out"
Write-Host "Copia ese archivo y envialo."
