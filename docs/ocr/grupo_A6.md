# Grupo A6 — OCR de imágenes del sistema de impresión de etiquetas

Fuente: `documentacion-excel-imagenes\opt\` (IMG_1732 a IMG_1741)
Libro: `IFS_Zebra_Printer_V3.0.xlsm`

---

## IMG_1732.jpeg

- Vista: hoja Excel (cinta Home activa)
- Hoja activa: no identificable por nombre; vista de hoja de cálculo con preview de etiqueta
- Fórmulas RSLinx/DDE visibles: ninguna
- Fórmula en barra de fórmulas: `=CONCATENATE(Zebra!A14,Zebra!A13,Zebra!A15)`
- Tags PLC: Ninguno (referencia a hoja `Zebra`, no DDE)
- Encabezados de columna / celdas clave: Filas 1-34 visibles; celda con fórmula activa (no se ve nombre de celda en el selector de nombre)
- Código VBA: no aplica
- Botones o controles: `BOTON MANUAL IMPRESION` (botón azul grande a la derecha)
- Ilegible: nombre de hoja activa; valor exacto de celdas Zebra!A13/A14/A15
- Contenido de la etiqueta (preview): `ID5SU12`, `Page 1`, `*MY26N098709*`, código de barras `MY26N098709`, `11:11`, `12-Dec`, número `2`, número `7`

---

## IMG_1733.jpeg

- Vista: hoja Excel (cinta Home activa)
- Hoja activa: no identificable por nombre
- Fórmulas RSLinx/DDE visibles: ninguna
- Fórmula en barra de fórmulas: `=Zebra!A13`
- Selector de nombre / celda activa: `B7`
- Tags PLC: Ninguno
- Encabezados de columna / celdas clave: `B7` seleccionada
- Código VBA: no aplica
- Botones o controles: `BOTON MANUAL IMPRESION`
- Ilegible: nombre de hoja; valor de `Zebra!A13`
- Contenido de la etiqueta: mismo que IMG_1732 (`ID5SU12`, `Page 1`, `*MY26N098709*`, código de barras `MY26N098709`, `11:11`, `12-Dec`)

---

## IMG_1734.jpeg

- Vista: hoja Excel (cinta Home activa)
- Hoja activa: no identificable por nombre
- Fórmulas RSLinx/DDE visibles: ninguna
- Fórmula en barra de fórmulas: `=NOW()`
- Selector de nombre / celda activa: `A6`
- Tags PLC: Ninguno
- Encabezados de columna / celdas clave: `A6` seleccionada
- Código VBA: no aplica
- Botones o controles: `BOTON MANUAL IMPRESION`
- Ilegible: nombre de hoja
- Contenido de la etiqueta: mismo preview de etiqueta (`ID5SU12`, `Page 1`, `*MY26N098709*`, código de barras, `MY26N098709`, `11:11`, `12-Dec`)
- Barra lateral izquierda visible con `SLOT`, `ID5S`, `3M1`

---

## IMG_1735.jpeg

- Archivo no encontrado: `D:\...\documentacion-excel-imagenes\opt\IMG_1735.jpeg` (ruta duplicada en el intento de lectura: `...\ECCSAProyects\ECCSAProyects\...`)
- No hay contenido que transcribir.

---

## IMG_1736.jpeg

- Vista: hoja Excel (cinta Developer activa)
- Hoja activa: no identificable por nombre
- Fórmulas RSLinx/DDE visibles: `{=RSLINX|Hussman!'Line_data_pos_15[0].Data.Cycle_time,L1,C1'}`
- Tags PLC: `Line_data_pos_15[0].Data.Cycle_time` (PLC/RSlínk: `Hussman`)
- Encabezados de columna / celdas clave: Columnas D E F G H I visibles; fila con valores `73 68 53 83 85 49 50 0`; segunda fila `77 89 50 54 78 48 57 56`; tercera fila `I D 5 S U 1 2`; cuarta `M Y 2 6 N 0 9 8`; número `7` en columna J
- Código VBA: no aplica
- Botones o controles: `BOTON MANUAL IMPRESION`
- Ilegible: celda activa exacta; nombre de hoja
- Pantalla superior (HMI/PLC): `HYDRAULIC RUN`, `FOAMING HEAD`, `HYDRAULIC RUN`, `6.04 BAR`
- Timestamp grande abajo: `12/12/2026 11:1:18`; `ID5SU12` parcial

---

## IMG_1737.jpeg

- Vista: editor VBA (Microsoft Visual Basic for Applications)
- Archivo: `IFS_Zebra_Printer_V3.0.xlsm - [Sheet2 (Code)]`
- Hoja activa: `Sheet2 (Code)` (ventana de código de hoja)
- Fórmulas RSLinx/DDE visibles: no aplica (VBA)
- Tags PLC: no aplica
- Encabezados de columna / celdas clave: no aplica
- Código VBA (transcripción literal):

```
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

Private Sub Worksheet_SelectionChange(ByVal Target As Range
End Sub
```

- Botones o controles: `CommandButton1`, `BTN_IMPRIMIR`
- Ilegible: parte final de `Worksheet_SelectionChange` (línea cortada); posible carácter extra tras `PrintOut` en segundo `If`

---

## IMG_1738.jpeg

- Vista: hoja Excel (cinta Developer activa)
- Hoja activa: no identificable por nombre
- Fórmulas RSLinx/DDE visibles: `{=RSLINX|Hussman!'Line_data_pos_15[0].Data.Nomenclature.Data[8],L1,C1'}`
- Tags PLC: `Line_data_pos_15[0].Data.Nomenclature.Data[8]` (PLC/RSlínk: `Hussman`)
- Encabezados de columna / celdas clave: Columnas B C D E F G H I J; datos amarillos `73 68 53 83 85 49 50 0` / `77 89 50 54 78 48 57 56`; filas `I D 5 S U 1 2`, `M Y 2 6 N 0 9 8`, número `7`
- Código VBA: no aplica
- Botones o controles: ninguno visible además de cinta Developer
- Ilegible: celda activa; nombre de hoja
- Pantalla superior (HMI/PLC): `HYDRAULIC STOP`, `FOAMING HEAD`, `HYDRAULIC STOP`, `6.04 BAR`
- Timestamp grande abajo: `12/12/2026 11:1:18`

---

## IMG_1739.jpeg

- Vista: hoja Excel (cinta Developer activa)
- Hoja activa: no identificable por nombre
- Fórmulas RSLinx/DDE visibles: `{=RSLINX|Hussman!'Line_data_pos_15[0].Data.Nomenclature.Data[9],L1,C1'}`
- Tags PLC: `Line_data_pos_15[0].Data.Nomenclature.Data[9]` (PLC/RSlínk: `Hussman`)
- Encabezados de columna / celdas clave: mismas columnas y datos amarillos que IMG_1738; `I D 5 S U 1 2`, `M Y 2 6 N 0 9 8`, número `7`
- Código VBA: no aplica
- Botones o controles: ninguno visible además de cinta Developer
- Ilegible: celda activa; nombre de hoja
- Pantalla superior (HMI/PLC): `HYDRAULIC STOP`, `FOAMING HEAD`, `HYDRAULIC STOP` (parcial)
- Timestamp grande abajo: `12/12/2026 11:1:18`

---

## IMG_1740.jpeg

- Vista: hoja Excel (cinta Developer activa)
- Hoja activa: no identificable por nombre
- Fórmulas RSLinx/DDE visibles: `{=RSLINX|Hussman!'Line_data_pos_15[0].Data.Nomenclature.Data[10],L1,C1'}`
- Tags PLC: `Line_data_pos_15[0].Data.Nomenclature.Data[10]` (PLC/RSlínk: `Hussman`)
- Encabezados de columna / celdas clave: mismas columnas y datos amarillos que IMG_1738/IMG_1739; `I D 5 S U 1 2`, `M Y 2 6 N 0 9 8`, número `7`
- Código VBA: no aplica
- Botones o controles: ninguno visible además de cinta Developer
- Ilegible: celda activa; nombre de hoja
- Pantalla superior (HMI/PLC): `HYDRAULIC RUN`, `FOAMING HEAD`, `HYDRAULIC RUN`, `6.04 BA` (parcial)
- Timestamp grande abajo: `12/12/2026 11:1:18`

---

## IMG_1741.jpeg

- Vista: hoja Excel (cinta Developer activa)
- Hoja activa: no identificable por nombre
- Fórmulas RSLinx/DDE visibles: `{=RSLINX|Hussman!'Line_data_pos_15[0].Data.Cycle_time,L1,C1'}`
- Tags PLC: `Line_data_pos_15[0].Data.Cycle_time` (PLC/RSlínk: `Hussman`)
- Encabezados de columna / celdas clave: mismas columnas y datos amarillos que IMG_1736/1738/1739/1740; `I D 5 S U 1 2`, `M Y 2 6 N 0 9 8`, número `7`
- Código VBA: no aplica
- Botones o controles: ninguno visible además de cinta Developer
- Ilegible: celda activa; nombre de hoja
- Pantalla superior (HMI/PLC): `HYDRAULIC STOP`, `FOAMING HEAD`, `HYDRAULIC STOP` (parcial)
- Timestamp grande abajo: `12/12/2026 11:1:18`

---

## Resumen de tags PLC y fórmulas DDE observadas

| Imagen | Fórmula DDE completa | Tag PLC |
|---|---|---|
| IMG_1736 | `{=RSLINX|Hussman!'Line_data_pos_15[0].Data.Cycle_time,L1,C1'}` | `Line_data_pos_15[0].Data.Cycle_time` |
| IMG_1738 | `{=RSLINX|Hussman!'Line_data_pos_15[0].Data.Nomenclature.Data[8],L1,C1'}` | `Line_data_pos_15[0].Data.Nomenclature.Data[8]` |
| IMG_1739 | `{=RSLINX|Hussman!'Line_data_pos_15[0].Data.Nomenclature.Data[9],L1,C1'}` | `Line_data_pos_15[0].Data.Nomenclature.Data[9]` |
| IMG_1740 | `{=RSLINX|Hussman!'Line_data_pos_15[0].Data.Nomenclature.Data[10],L1,C1'}` | `Line_data_pos_15[0].Data.Nomenclature.Data[10]` |
| IMG_1741 | `{=RSLINX|Hussman!'Line_data_pos_15[0].Data.Cycle_time,L1,C1'}` | `Line_data_pos_15[0].Data.Cycle_time` |

Fórmulas no-DDE: `=CONCATENATE(Zebra!A14,Zebra!A13,Zebra!A15)` (IMG_1732), `=Zebra!A13` (IMG_1733), `=NOW()` (IMG_1734).

Archivo faltante del grupo: IMG_1735.jpeg (no existe en la ruta indicada).