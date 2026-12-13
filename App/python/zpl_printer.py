"""Impresión ZPL directa vía socket TCP (puerto 9100) o impresora Windows (USB)."""
import socket
import ctypes
from ctypes import wintypes

def send_zpl(ip, port, zpl, timeout=5.0):
    try:
        with socket.create_connection((ip, int(port)), timeout=timeout) as s:
            s.sendall(zpl.encode("utf-8"))
        return {"ok": True}
    except Exception as e:
        return {"ok": False, "error": str(e)}

def send_zpl_usb(printer_name, zpl):
    """Envía ZPL en modo RAW a una impresora instalada en Windows (USB o red)."""
    if not printer_name:
        return {"ok": False, "error": "Nombre de impresora no configurado"}
    try:
        winspool = ctypes.WinDLL("winspool.drv")
        hPrinter = wintypes.HANDLE()
        if not winspool.OpenPrinterW(printer_name, ctypes.byref(hPrinter), None):
            return {"ok": False, "error": f"No se pudo abrir '{printer_name}'"}
        try:
            class DOC_INFO_1(ctypes.Structure):
                _fields_ = [("pDocName", wintypes.LPWSTR),
                            ("pOutputFile", wintypes.LPWSTR),
                            ("pDatatype", wintypes.LPWSTR)]
            doc = DOC_INFO_1("EtiquetaUniBody", None, "RAW")
            if not winspool.StartDocPrinterW(hPrinter, 1, ctypes.byref(doc)):
                return {"ok": False, "error": "StartDocPrinter fallo"}
            try:
                if not winspool.StartPagePrinter(hPrinter):
                    return {"ok": False, "error": "StartPagePrinter fallo"}
                try:
                    data = zpl.encode("utf-8")
                    written = wintypes.DWORD(0)
                    if not winspool.WritePrinter(hPrinter, data, len(data), ctypes.byref(written)):
                        return {"ok": False, "error": "WritePrinter fallo"}
                    if written.value != len(data):
                        return {"ok": False, "error": f"Escritos {written.value}/{len(data)} bytes"}
                finally:
                    winspool.EndPagePrinter(hPrinter)
            finally:
                winspool.EndDocPrinter(hPrinter)
        finally:
            winspool.ClosePrinter(hPrinter)
        return {"ok": True}
    except Exception as e:
        return {"ok": False, "error": str(e)}

def test_printer(ip, port):
    zpl = "^XA^FO50,50^A0N,40,40^FDPRUEBA ETIQUETA UNIBODY^FS^XZ"
    return send_zpl(ip, port, zpl)

def test_printer_usb(printer_name):
    zpl = "^XA^FO50,50^A0N,40,40^FDPRUEBA ETIQUETA UNIBODY^FS^XZ"
    return send_zpl_usb(printer_name, zpl)

def list_printers():
    """Lista las impresoras instaladas en Windows (para el selector USB)."""
    try:
        import subprocess
        out = subprocess.check_output(
            ["powershell", "-NoProfile", "-Command",
             "Get-Printer | Select-Object -ExpandProperty Name"],
            text=True, timeout=15, creationflags=0x08000000)
        names = [line.strip() for line in out.splitlines() if line.strip()]
        return {"ok": True, "printers": names}
    except Exception as e:
        return {"ok": False, "error": str(e), "printers": []}
