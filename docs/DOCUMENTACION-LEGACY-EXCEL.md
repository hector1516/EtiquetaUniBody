# Sistema actual de impresión de etiquetas (Excel + RSLinx + Zebra)

> Documentación reconstruida por OCR de 59 fotografías de pantalla
> (`documentacion-excel-imagenes/`, IMG_1690 a IMG_1748).
> Fuente: libro `IFS_Zebra_Printer_V3.0.xlsm` abierto en Excel, con datos
> leídos del PLC Allen-Bradley vía RSLinx por DDE.

Los nombres de tags, fórmulas y código VBA se transcriben **literalmente**.
Los puntos marcados como *(inferido)* no se leen con certeza en las fotos y
deben confirmarse abriendo el libro.

---

## 1. Resumen ejecutivo

El sistema actual **no tiene programa propio**. Es un libro de Excel
habilitado para macros que:

1. Lee valores del PLC Allen-Bradley por **RSLinx DDE** (topic `Hussman`).
2. Guarda cada dato como **código ASCII** en una fila de celdas.
3. Convierte código → carácter con `CHAR()` y arma el texto con `CONCATENATE()`.
4. Cuando una celda de trigger vale **10** o **20**, el evento
   `Worksheet_Calculate` dispara `PrintOut` del rango `Formatos!A1:E7`.
5. El rango se imprime en la **Zebra** (impresora del sistema Windows).

El trigger dispara dos veces porque **cada ciclo de espumado consume dos
etiquetas**: el valor 10 imprime la primera y el valor 20 imprime la segunda.
Ambas salen del mismo rango y con los mismos datos; cambia solo el momento.

---

## 2. Arquitectura actual

```
 PLC Allen-Bradley ("Hussman")
   Line_data_pos_15[0].Data.*
            │
            │  RSLinx Classic  (servidor DDE)
            ▼
 Excel  IFS_Zebra_Printer_V3.0.xlsm
   ├─ hoja de datos   → códigos ASCII por carácter
   ├─ CHAR()          → texto
   ├─ CONCATENATE()   → Nombre / Serie / MP / Slot
   ├─ hoja "Zebra"    → maqueta de etiqueta
   └─ hoja "Formatos" → rango imprimible A1:E7
            │
            ▼
 Impresora Zebra (driver Windows)
```

---

## 3. Fuente de datos: RSLinx DDE

Todas las celdas de entrada usan la misma forma de fórmula matricial:

```
{=RSLINX|Hussman!'Line_data_pos_15[0].Data.<ITEM>,L1,C1'}
```

- Servidor DDE: `RSLINX`
- Topic (nombre del dispositivo PLC): `Hussman`
- Item: ruta del tag en el ControlLogix
- `L1,C1`: fila/columna de la tabla/estructura dentro del PLC

No hay OPC, no hay DLL, no hay programa intermedio. Es DDE puro, que solo
existe en Excel de 32/64 bits con RSLinx Classic instalado y sesión iniciada.

---

## 4. Inventario de tags del PLC

Estructura raíz: `Line_data_pos_15[0].Data`

| # | Tag (item DDE literal) | Uso en la etiqueta | Formato | Valor de ejemplo |
|---|---|---|---|---|
| 1 | `Line_data_pos_15[0].Data.Nomenclature.Data[0]` … `Data[10]` | Nombre del producto (Nom) | 11 celdas, código ASCII → `CHAR()` → `CONCATENATE()` | 73,68,53,83,85,49,50,0… = `ID5SU12` |
| 2 | `Line_data_pos_15[0].Data.BugNr` | MalePlug (MP) | entero directo | `2` |
| 3 | `Line_data_pos_15[0].Data.SerialNr.Data[0]` … `Data[10]` | Número de serie (Nr. Serie) | 11 celdas, ASCII → `CHAR()` → `CONCATENATE()` | 77,89,50,54,78,48,57,56,55,48,57 = `MY26N098709` |
| 4 | `Line_data_pos_15[0].Data.Slot` | Slot / estación | entero directo | `7` |
| 5 | `Line_data_pos_15[0].Data.Cycle_time` *(inferido)* | Tiempo de ciclo | entero, se muestra como `Cycle Ti...` en columnas K/L/M | `710` entre `0 0 0` de relleno |
| 6 | `J1` (celda, no tag) | **Trigger de impresión** | entero comparado por VBA | `10` y `20` |

### 4.1 Decodificación ASCII verificada

`Nom` (fila 1 → fila 6 con `CHAR`), valores vistos en pantalla:

| Celda | B1 | C1 | D1 | E1 | F1 | G1 | H1 | I1 |
|---|---|---|---|---|---|---|---|---|
| ASCII | 73 | 68 | 53 | 83 | 85 | 49 | 50 | 0 |
| Carácter | I | D | 5 | S | U | 1 | 2 | (vacío) |

Resultado concatenado: **`ID5SU12`**

`Serie` (fila 3 → fila 8 con `CHAR`):

| Celda | B3 | C3 | D3 | E3 | F3 | G3 | H3 | I3 |
|---|---|---|---|---|---|---|---|---|
| ASCII | 77 | 89 | 50 | 54 | 78 | 48 | 57 | 56 |
| Carácter | M | Y | 2 | 6 | N | 0 | 9 | 8 |

Con los índices `Data[8]=55 ('7')`, `Data[9]=48 ('0')`, `Data[10]=57 ('9')`
se completa: **`MY26N098709`**

El `0` se trata como relleno: `=IF(B1=0,"",CHAR(B1))`.

---

## 5. Estructura del libro

### 5.1 Hoja de datos (principal)

| Fila | Col. A | Contenido |
|---|---|---|
| 1 | `Nom` | códigos ASCII de `Nomenclature.Data[0..10]` |
| 2 | `MalePlug` (`Ma...Plug`) | `BugNr` |
| 3 | `Nr. Serie` | códigos ASCII de `SerialNr.Data[0..10]` |
| 4 | `Slot` | `Slot` |
| 5 | `Nom` | resultado de `CHAR()` fila 1 |
| 6 | `MP` | resultado de fila 2 |
| 7 | `Ser` | resultado de `CHAR()` fila 3 |
| 8 | `Slot` | resultado de fila 4 |
| 11-13 | — | vista previa de la etiqueta ya formada |
| K/L/M | — | `Cycle_time` y rellenos `0 0 0` |

Fórmulas literales observadas:

```excel
=IF(B1=0,"",CHAR(B1))
=IF(D1=0,"",CHAR(D1))
=IF(E1=0,"",CHAR(E1))
=IF(F1=0,"",CHAR(F1))
=IF(G1=0,"",CHAR(G1))
=IF(H1=0,"",CHAR(H1))
=IF(J1=0,"",CHAR(J1))
=CHAR(B3)
=CHAR(C3)
=CHAR(D3)
=CHAR(E3)
=CHAR(F3)
=CHAR(G3)
=CHAR(H3)
=CHAR(I3)
=CHAR(J3)
=CHAR(K3)
=CHAR(L3)
=CONCATENATE(B6,C6,D6,E6,F6,G6,H6,I6,J6,K6,L6)
=CONCATENATE(B8,C8,D8,E8,F8,G8,H8,I8,J8,K8,L8)
=CONCATENATE(Zebra!A14,Zebra!A13,Zebra!A15)
=NOW()
=TODAY()
=Zebra!A12
=Zebra!A13
```

### 5.2 Hoja `Zebra`

Contiene la maqueta y las piezas de texto ya formadas
(`Zebra!A12`, `A13`, `A14`, `A15`). La hoja de datos la referencia
para reutilizar los mismos valores.

### 5.3 Hoja `Formatos`

Contiene la etiqueta lista para papel. **Es el rango que se manda a la
impresora**: `A1:E7`.

### 5.4 Botones

| Nombre del control | Acción |
|---|---|
| `BTN_IMPRIMIR` / visible como `BOTON MANUAL IMPRESION` | imprime `Formatos!A1:E7` a demanda |
| `CommandButton1` | vacío (`Private Sub CommandButton1_Click()` sin cuerpo) |

---

## 6. Trigger: por qué imprime dos veces

Código VBA literal de la hoja (`Sheet2 (Code)`):

```vba
Private Sub CommandButton1_Click()
End Sub

Private Sub BTN_IMPRIMIR_Click()
    Sheets("Formatos").Range("A1:E7").PrintOut
End Sub

Private Sub Worksheet_Calculate()
    If Range("J1").Value = 10 Then
        Sheets("Formatos").Range("A1:E7").PrintOut
    End If

    If Range("J1").Value = 20 Then
        Sheets("Formatos").Range("A1:E7").PrintOut
    End If
End Sub

Private Sub Worksheet_SelectionChange(ByVal Target As Range)
End Sub
```

Interpretación:

- `Worksheet_Calculate` se ejecuta en **cada recálculo** de la hoja, y la hoja
  recalcula todo el tiempo porque contiene `=NOW()` y `=TODAY()`.
- Por eso la condición **no es un flanco**: mientras `J1` valga 10, cada
  recálculo imprime otra etiqueta. Esto es una fuente conocida de etiquetas
  duplicadas y de impresión en ráfaga.
- `J1 = 10` → primera etiqueta del ciclo.
- `J1 = 20` → segunda etiqueta del ciclo.
- El mismo rango y los mismos datos: **las dos etiquetas son idénticas**.
  El valor 10/20 solo indica que el ciclo va en la mitad o al final.

> La celda `J1` no debe tener fórmula propia: si la tuviera, su valor
> cambiaría con el recálculo y el disparo nunca sería estable.
>
> **Tag confirmado por el usuario (IMG_1736):** `J1` lee
> `Line_data_pos_15[0].Data.Cycle_time` por RSLinx. Es el tag que pasa por
> `10` y `20` en cada ciclo. La referencia de celda no se lee en la foto,
> pero el tag de la barra de fórmulas sí, y el usuario lo confirma como el
> que dispara la impresión.

---

## 7. Contenido de la etiqueta impresa

Maqueta observada en `Formatos!A1:E7` y en la vista previa (marca de agua
`Page 1`):

```
        ┌──────────────────────────────┐
        │  7                       2   │   Slot / MalePlug
        │                              │
        │  ID5SU12                     │   Nomenclature (vertical)
        │                              │
        │  *MY26N098709*               │   Serial, Code128
        │  MY26N098709                 │   Serial legible
        │  12/12/2026 11:11            │   NOW()
        │  12-Dec                      │
        └──────────────────────────────┘
```

Campos y origen:

| Campo impreso | Origen |
|---|---|
| `ID5SU12` | `Nomenclature` (CHAR + CONCATENATE) |
| `MY26N098709` | `SerialNr` (CHAR + CONCATENATE), también en Code128 |
| `2` | `BugNr` (MalePlug) |
| `7` | `Slot` |
| `12/12/2026 11:11` | `=NOW()` al momento de imprimir |
| `12-Dec` | `=TODAY()` / formato de fecha |

---

## 8. Flujo de trabajo actual, paso a paso

1. El PLC termina de armar la pieza y escribe en
   `Line_data_pos_15[0].Data.*` el nombre, el serial, el MalePlug y el slot.
2. RSLinx Classic publica esos valores por DDE con topic `Hussman`.
3. Excel, al recalcular (continuamente, por `NOW()`), refresca las celdas DDE.
4. Las filas 5-8 convierten ASCII a texto con `CHAR()` y `CONCATENATE()`.
5. La hoja `Zebra` rearma el texto y la hoja `Formatos` lo maqueta.
6. `Worksheet_Calculate` compara `J1`:
   - `J1 = 10` → `PrintOut` de `Formatos!A1:E7` (etiqueta 1).
   - `J1 = 20` → `PrintOut` de `Formatos!A1:E7` (etiqueta 2).
7. El operador también puede imprimir cuando quiera con
   `BOTON MANUAL IMPRESION` (`BTN_IMPRIMIR`).

---

## 9. Limitaciones del sistema actual

| Problema | Consecuencia |
|---|---|
| DDE (`RSLINX\|...`) | Solo funciona con RSLinx Classic abierto, Excel de escritorio y la misma sesión de Windows. No hay versión para servidor ni para otro equipo. |
| `Worksheet_Calculate` sin detección de flanco | Imprime en ráfaga mientras `J1` valga 10 o 20. Etiquetas duplicadas. |
| Lectura carácter por carácter (11 celdas por campo) | Si el PLC cambia el largo del string, hay que editar celdas y fórmulas. |
| Conversión ASCII manual (`CHAR`) | Cualquier carácter fuera de rango rompe el texto. |
| Sin auditoría | No queda registro de qué se imprimió, cuándo ni con qué datos. |
| Sin reintento / sin cola | Si la Zebra está apagada o sin papel, la impresión se pierde. |
| Trigger y plantilla acoplados a celdas | Cambiar la etiqueta o el trigger implica editar Excel y VBA. |
| `PrintOut` usa el driver de Windows | Depende de la impresora predeterminada, tamaño de papel y márgenes del driver; no hay control ZPL. |

---

## 10. Mapeo al sistema nuevo (Tauri + FastAPI)

El sistema nuevo **no necesita** leer 11 celdas por campo ni convertir ASCII a mano:
el backend lee el tag y convierte el arreglo de códigos ASCII a texto (`CHAR_ARRAY`).

| Dato | Tag actual (Excel) | Tag en la app | Tipo | Variable de app |
|---|---|---|---|---|
| Nombre | `...Nomenclature.Data[0..10]` | `Line_data_pos_15[0].Data.Nomenclature` | `CHAR_ARRAY` | `NOMENCLATURE` |
| Serie | `...SerialNr.Data[0..10]` | `Line_data_pos_15[0].Data.SerialNr` | `CHAR_ARRAY` | `SERIAL` |
| MalePlug | `...BugNr` | `Line_data_pos_15[0].Data.BugNr` | `DINT` | `MALEPLUG` |
| Slot | `...Slot` | `Line_data_pos_15[0].Data.Slot` | `DINT` | `SLOT` |
| Trigger | celda `J1` (10 / 20) | `Line_data_pos_15[0].Data.Cycle_time` | `DINT` | `TRIGGER` |

Configuración equivalente en la app:

- **Modo de trigger:** `valor` (no booleano).
- **Valor que dispara:** `10` — solo uno, igual que el sistema actual pero
  sin el valor 20.
- **Etiquetas por disparo:** `2`.

> **Decisión de diseño:** el PLC no necesita programar dos valores. Basta con
> un trigger en `10` y la app imprime las etiquetas configuradas seguidas.
> Es equivalente al comportamiento de Excel (que imprimía en 10 y en 20) pero
> con una sola condición que mantener.

> **Mejora obligatoria:** el trigger nuevo debe ser **por flanco** (valor
> nuevo ≠ valor anterior), no por recálculo. Eso elimina las etiquetas
> duplicadas del sistema actual.

Campos de la etiqueta en el diseñador nuevo:

| Objeto | Texto | Fuente |
|---|---|---|
| Texto `Slot` | `{SLOT}` | tag `Slot` |
| Texto `MalePlug` | `{MALEPLUG}` | tag `BugNr` |
| Texto `Nombre` | `{NOMENCLATURE}` | tag `Nomenclature` |
| Código de barras Code128 | `{SERIAL}` | tag `SerialNr` |
| Texto `Serie` | `{SERIAL}` | tag `SerialNr` |
| Texto `Fecha` | `{FECHA_HORA}` | sistema (`NOW`) |

### Configuración por defecto (instalar y usar)

La app se instala ya configurada con estos valores:

| Clave | Valor por defecto |
|---|---|
| `sql_server` | `10.96.16.114` |
| `sql_database` | `hussmann_Insight` |
| `sql_user` | `HInsightUser` |
| `sql_password` | `PatcONS3St3Nts1d` |
| `trigger_mode` | `value` |
| `trigger_values` | `10` |
| `labels_per_trigger` | `2` |
| `plc_ip` | `10.96.32.12` |
| `plc_slot` | `0` |
| `trigger_tag` | `Line_data_pos_15[0].Data.Cycle_time` |
| `printer_mode` | `network` (Ethernet) |
| `printer_ip` | `10.96.18.108` |
| `printer_port` | `9100` |
| `printer_dpi` | `203` |
| `printer_name` | `ZDesigner ZT421-203dpi ZPL` (modo USB) |

Los cinco tags del PLC se crean solos en la primera ejecución
(`database.py` → `DEFAULT_PLC_TAGS`). La única pieza que hay que ajustar en
planta es **`plc_ip`**, porque el Excel se conectaba por RSLinx (tópico
`Hussman`), no por IP.

> **Confirmado:** el tag del trigger es `Line_data_pos_15[0].Data.Cycle_time`
> (foto IMG_1736). No hay que cambiarlo en planta: ya viene configurado.

---

## 11. Evidencia por imagen

| Imagen(es) | Aporta |
|---|---|
| IMG_1690 | libro `IFS_Zebra_Printer_V3.0.xlsm`, fórmula `Nomenclature.Data[0]`, estructura de filas, etiqueta `ID5SU12` / `MY26N098709` |
| IMG_1691–1696 | `Nomenclature.Data[1]`, `[2]`, `[3]`, `[4]`, `[6]`, `[7]` |
| IMG_1697 | `Data.BugNr`, panel RSLinx a la izquierda |
| IMG_1698–1701 | `SerialNr.Data[0]`, `[1]`, `[2]` |
| IMG_1702–1706 | `SerialNr.Data[3]` … `[7]`, primera fórmula `=IF(B1=0,"",CHAR(B1))` |
| IMG_1708–1714 | fórmulas `=IF(D1..H1=0,"",CHAR(...))`, fila CHAR completa |
| IMG_1715 | `Data.BlugNr` (escritura de pantalla de `BugNr`) |
| IMG_1716–1723 | `=CHAR(B3)` … `=CHAR(I3)`, bloque `Nom/MP/Ser/Slot` |
| IMG_1724 | `Data.BlugNr` |
| IMG_1725–1727 | `=NOW()`, `=CONCATENATE(B6..L6)`, `=CONCATENATE(B8..L8)` |
| IMG_1728 | `Data.Slot`, botón `BOTON MANUAL IMPRESIO...` |
| IMG_1729–1732 | hoja `Zebra`: `=Zebra!A12`, `=CONCATENATE(Zebra!A14,Zebra!A13,Zebra!A15)` |
| IMG_1734 | `=NOW()` en la maqueta |
| IMG_1735 | maqueta final: `A1="7"`, `E1="2"`, `ID5SU12`, `*MY26N098709*`, `=TODAY()` |
| IMG_1736 | `Data.Cycle_time`, HMI `HYDRAULIC RUN / FOAMING HEAD / 6.04 BAR` |
| **IMG_1737** | **código VBA completo del trigger 10 / 20 y `BTN_IMPRIMIR`** |
| IMG_1738–1740 | `Nomenclature.Data[8]`, `[9]`, `[10]` |
| IMG_1741 | `Data.Cycle_time` |
| IMG_1742–1744 | `SerialNr.Data[8]`, `[9]`, `[10]` |
| IMG_1745–1748 | `=IF(J1=0,"",CHAR(J1))`, `=CHAR(J3)`, `=CHAR(K3)`, `=CHAR(L3)`, etiqueta `MY26N098710` |

---

## 12. Puntos a confirmar abriendo el libro

1. Nombre real de la hoja que contiene `J1` (el módulo dice `Sheet2 (Code)`,
   pero la hoja podría estar renombrada).
2. Tag del PLC que alimenta `J1` (candidato: `Cycle_time`).
3. Si `10` y `20` son valores de un contador de ciclo o de una etapa.
4. Nombre exacto de las hojas `Zebra` y `Formatos`.
5. Tamaño de etiqueta en mm y DPI de la Zebra (ZT231: 203 o 300).
6. Si existen más columnas de datos (`Cycle_time` en K/L/M, columnas N en
   adelante) que no aparecen en las fotos.

---

## 13. Transcripciones crudas

Las transcripciones por grupo de imágenes están en:

- `docs/ocr/grupo_A2.md` — IMG_1692 a IMG_1701
- `docs/ocr/grupo_A3.md` — IMG_1702 a IMG_1711
- `docs/ocr/grupo_A4.md` — IMG_1712 a IMG_1721
- `docs/ocr/grupo_A5.md` — IMG_1722 a IMG_1731
- `docs/ocr/grupo_A6.md` — IMG_1732 a IMG_1741
- `docs/ocr/grupo_A7.md` — IMG_1742 a IMG_1748

Imágenes optimizadas para OCR: `documentacion-excel-imagenes/opt/`
(1800 px, recortadas del original de 5712 px).
