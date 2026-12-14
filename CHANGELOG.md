# Changelog

Todas las versiones notables de EtiquetaUniBody. Formato basado en
[Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y versionado
semántico.

## [1.1.1] — 2026-12-14

### Añadido

- **Aviso de sincronización**: banner en el Dashboard cuando hay etiquetas
  pendientes de SQL Server o la última sincronización falló, con botón
  "Sincronizar ahora".
- **Exportación por rango de meses**: la tarjeta "Datos y respaldo" permite
  elegir mes inicial y final para exportar solo esos meses.
- **Mantenimiento automático**: al arrancar se conservan solo los 10 respaldos
  más recientes, se borran restos de exportaciones interrumpidas y se rota
  `app.log` si supera 5 MB.

### Limpieza

- Eliminado el backend Python, `backend_entry.py`, specs de PyInstaller,
  `requirements.txt`, `App/python`, `check-backend.cjs` y el workflow que
  construía el sidecar. CI ahora compila frontend + tests de Rust.
- README actualizado al stack Rust.

## [1.1.0] — 2026-12-14

### Cambiado

- **Núcleo Rust**: se eliminó el backend Python y el sidecar. Toda la lógica
  (configuración, PLC, ZPL, impresión, auditoría) corre dentro del ejecutable
  Tauri; la interfaz usa IPC `invoke()` en lugar de HTTP.
- **Sin dependencias de red**: la app arranca y opera en la PC de planta sin
  internet, sin Python y sin frameworks adicionales.
- **PLC Allen-Bradley**: lectura EtherNet/IP directa (`rust-ethernet-ip`), con
  soporte de slot/backplane y arreglos de caracteres (SINT) para Nombre y Serie.
- **Auditoría mensual**: la base local se separa por mes en
  `%APPDATA%\EtiquetaUniBody\audit\YYYY-MM.db`, con migración automática de la
  tabla `local_audit` anterior y sincronización a SQL Server por ODBC.
- **Historial**: selector de mes y opción "Todos los meses".
- **Datos portátiles**: nueva tarjeta "Datos y respaldo" en Configuración con
  exportación/importación de un ZIP que incluye `manifest.json`, `config.json`,
  base núcleo y todas las bases mensuales. La importación crea un respaldo previo
  y fusiona la auditoría sin duplicar registros.
- **Modo portable**: si existe una carpeta `data\` junto al ejecutable, se usa
  como carpeta de datos.
- **Instalador**: se quitó el binario externo; se conserva la instalación
  silenciosa del VC++ Redistributable.

## [1.0.9] — 2026-12-14

### Corregido

- **Backend onefile real**: el instalador ahora incluye el backend completo (27 MB,
  autocontenido). Antes se bundleaba solo el bootloader de 0.38 MB de la build onedir,
  que no arrancaba en la PC de planta por falta de `_internal/`.
- **Logging en Rust**: se crea `%APPDATA%\\EtiquetaUniBody\\app.log` desde el arranque
  con la ruta encontrada, PID, errores de spawn y código de salida.
- **Splash eliminado**: la app entra directo; el indicador del sidebar muestra el estado
  del backend.
- **VC++ Redistributable**: el instalador lo instala en silencio si falta.
- **Guardia de build**: `beforeBuildCommand` falla si el backend pesa < 20 MB.

## [1.0.8] — 2026-12-14

### Añadido

- **Verificación de VC++ Redistributable en el instalador**: si falta
  `msvcp140.dll`, el instalador muestra un mensaje y abre la página de
  descarga de Microsoft antes de instalar.

## [1.0.7] — 2026-12-14

### Corregido

- Mensaje de error del splash: la ruta del log ahora apunta a
  `%APPDATA%\EtiquetaUniBody\app.log` (antes decía una carpeta `logs`
  inexistente).

## [1.0.6] — 2026-12-14

### Cambiado

- Backend compilado en modo **onedir** (carpeta en lugar de un solo exe).
  Arranque instantáneo, sin extracción a TEMP. Elimina los problemas de
  bloqueo de Windows y la espera de 20-30 s.

## [1.0.5] — 2026-12-14

### Mejorado

- Splash screen con panel de logs en vivo del backend y banner semi-translúcido
  para mejor legibilidad del texto sobre el fondo animado.

## [1.0.4] — 2026-12-14

### Corregido

- El backend empaquetado (PyInstaller, modo windowed) no arrancaba porque
  `sys.stdout` era `None`. Se redirige a un log antes de iniciar uvicorn.
- Se añadió `pyodbc` a los hidden imports para que la sincronización con
  SQL Server funcione en el binario compilado.
- Defaults de PLC (10.96.32.12, slot 0) e impresora (10.96.18.108, 203 dpi)
  ya vienen en el binario.

## [1.0.3] — 2026-12-13

### Añadido

- **Splash screen de carga**: fondo animado (Shape Waves) con checklist de los
  pasos de arranque (backend, config, tags, PLC, impresora, SQL, versión).
  Timeout de 20 s, botón Reintentar/Cerrar y "Continuar de todos modos" si
  solo fallan pasos no críticos. Error boundary para que un fallo del fondo
  no bloquee la app.

## [1.0.2] — 2026-12-13

### Añadido

- **Impresora USB**: además de Ethernet, la app puede imprimir a una
  impresora Zebra instalada en Windows (modo RAW). Selector de modo en
  Ajustes + detección automática de impresoras instaladas.
- El botón "Probar" y la reimpresión de auditoría respetan el modo elegido.

## [1.0.1] — 2026-12-13

### Añadido

- **Actualización segura**: la app solo se actualiza tras 5 minutos de
  inactividad y sin impresión en curso. Muestra un aviso con cuenta regresiva
  de 10 s cancelable por actividad, y permite "Actualizar ahora" o "Posponer 1 h".
  Evita pérdida de datos durante la actualización.

## [1.0.0] — 2026-12-12

Primera versión para planta. Sustituye el libro `IFS_Zebra_Printer_V3.0.xlsm`
(Excel + RSLinx DDE + macros VBA) por una aplicación de escritorio.

### Añadido

- **Configuración preinstalada**: los cinco tags del PLC del sistema anterior
  (`Nombre`, `Serie`, `MalePlug`, `Slot`, `Trigger` bajo
  `Line_data_pos_15[0].Data`) se crean solos en la primera ejecución.
- **SQL Server de planta por defecto**: `10.96.16.114` / `hussmann_Insight` /
  `HInsightUser`, con migración automática desde los valores anteriores.
- **Tipo de tag `CHAR_ARRAY`**: convierte a texto el arreglo de códigos ASCII
  que el PLC guarda en `Nomenclature` y `SerialNr`, equivalente a la fórmula
  `=IF(x=0,"",CHAR(x))` del Excel. Acepta arreglo plano, `{"Data": [...]}` y
  estructuras anidadas.
- **Plantilla de etiqueta por defecto** «Etiqueta Unibody 100x60» con la
  maqueta real: nombre, male plug, slot, código de barras Code128 del serial y
  fecha/hora.
- **Etiquetas por disparo**: campo configurable; un único valor de trigger
  (`10`) imprime N etiquetas seguidas. Ya no hace falta programar el valor `20`.
- **Disparo por flanco**: se evalúa el paso a un valor configurado viniendo de
  fuera del conjunto. Elimina las etiquetas duplicadas que producía
  `Worksheet_Calculate` en el Excel.
- **Simulación de disparo** desde el panel, para probar sin PLC conectado.
- **Monitor en vivo** de valores de tags del PLC.
- Exportación e importación de la configuración completa.
- Soporte de las resoluciones 203 y 300 dpi de la Zebra ZT231.
- Rotación de objetos en el diseñador, con traducción a ZPL.
- Tabla de auditoría con columna `Variables_JSON`, para cualquier número de
  tags sin cambiar el esquema.

### Cambiado

- `FECHA_HORA` ahora se imprime como `dd/mm/aaaa hh:mm`.
- Interfaz con tipografía del sistema, acento azul, modo claro y oscuro,
  barra lateral plegable y sin barras de desplazamiento.
- Detección de disparo por consulta cada 0.5 s sobre el tag configurado.

### Corregido

- `api.py` tenía el módulo duplicado: la copia antigua sobrescribía la nueva y
  anulaba el bucle de impresión de varias etiquetas.
- Rutas `GET /config/export` y `GET /system/accent-color` habían perdido su
  decorador y devolvían 404.
- La selección de objetos en el diseñador se perdía al agregar uno nuevo.

### Conocido

- La sintaxis exacta de los tags debe validarse contra el PLC físico: si
  `...Nomenclature` no resuelve, usar el miembro `...Nomenclature.Data` en la
  tabla de tags de Ajustes.
- `plc_ip` y `printer_ip` quedan como marcador hasta capturar las IP reales de
  planta.
