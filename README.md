# EtiquetaUniBody

Espumado Insight — generador e impresor de etiquetas (Zebra ZT421).

Stack: Tauri v2 (React + Vite + TypeScript + Tailwind) + núcleo Rust embebido
(configuración, PLC Allen-Bradley por EtherNet/IP, generación ZPL, impresión
TCP/USB, auditoría SQLite por mes, sincronización SQL Server por ODBC).

## Estructura

- `tauri/` — frontend + shell Tauri (Rust).
- `tauri/src-tauri/src/` — núcleo Rust: `db.rs`, `plc.rs`, `zpl.rs`,
  `printer.rs`, `remote.rs`, `commands.rs`, `state.rs`, `main.rs`.
- `tools/diagnostico-planta.ps1` — script de diagnóstico para la PC de planta.

## Desarrollo

Frontend + app:
```
cd tauri
npm install
npm run tauri dev
```

Pruebas del núcleo:
```
cd tauri/src-tauri
cargo test
```

## Build

```
cd tauri
npm run tauri build
```

El instalador incluye `vc_redist.x64.exe` y lo instala en silencio si falta
`msvcp140.dll`. No requiere Python, internet ni frameworks adicionales.

## Datos

Todo se guarda en `%APPDATA%\EtiquetaUniBody` (o en `data\` junto al
ejecutable en modo portable): base núcleo + `audit\YYYY-MM.db` por mes +
`backups\`. Configuración → "Datos y respaldo" exporta/importa un ZIP con
todo.
