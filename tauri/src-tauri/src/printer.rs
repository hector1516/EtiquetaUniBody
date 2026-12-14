//! Impresión ZPL: TCP 9100 (Ethernet) o RAW a una impresora de Windows (USB).
//! Equivalente a `App/python/zpl_printer.py`.

use serde_json::{json, Value};
use std::io::Write;
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

pub const TEST_ZPL: &str = "^XA^FO50,50^A0N,40,40^FDPRUEBA ETIQUETA UNIBODY^FS^XZ";

pub fn send_zpl(ip: &str, port: u16, zpl: &str) -> Value {
    let timeout = Duration::from_secs(5);
    let addrs = match (ip, port).to_socket_addrs() {
        Ok(a) => a.collect::<Vec<_>>(),
        Err(e) => return json!({"ok": false, "error": format!("{}", e)}),
    };
    let mut last_err = String::from("Sin direccion valida");
    for addr in addrs {
        match TcpStream::connect_timeout(&addr, timeout) {
            Ok(mut stream) => {
                let _ = stream.set_write_timeout(Some(timeout));
                return match stream.write_all(zpl.as_bytes()) {
                    Ok(_) => {
                        let _ = stream.flush();
                        json!({"ok": true})
                    }
                    Err(e) => json!({"ok": false, "error": format!("{}", e)}),
                };
            }
            Err(e) => last_err = format!("{}", e),
        }
    }
    json!({"ok": false, "error": last_err})
}

#[cfg(target_os = "windows")]
mod winspool {
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;

    pub type Handle = *mut c_void;

    #[repr(C)]
    #[allow(non_snake_case)]
    struct DocInfo1W {
        p_doc_name: *const u16,
        p_output_file: *const u16,
        p_datatype: *const u16,
    }

    #[link(name = "winspool")]
    extern "system" {
        fn OpenPrinterW(p: *const u16, h: *mut Handle, d: *mut c_void) -> i32;
        fn StartDocPrinterW(h: Handle, level: u32, info: *const c_void) -> u32;
        fn StartPagePrinter(h: Handle) -> i32;
        fn WritePrinter(h: Handle, buf: *const c_void, len: u32, written: *mut u32) -> i32;
        fn EndPagePrinter(h: Handle) -> i32;
        fn EndDocPrinter(h: Handle) -> i32;
        fn ClosePrinter(h: Handle) -> i32;
    }

    pub fn wide(s: &str) -> Vec<u16> {
        std::ffi::OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
    }

    pub fn send_raw(printer: &str, zpl: &str) -> Result<(), String> {
        if printer.trim().is_empty() {
            return Err("Nombre de impresora no configurado".to_string());
        }
        let name = wide(printer);
        let mut handle: Handle = std::ptr::null_mut();
        unsafe {
            if OpenPrinterW(name.as_ptr(), &mut handle, std::ptr::null_mut()) == 0 {
                return Err(format!("No se pudo abrir '{}'", printer));
            }
            let doc_name = wide("EtiquetaUniBody");
            let datatype = wide("RAW");
            let info = DocInfo1W {
                p_doc_name: doc_name.as_ptr(),
                p_output_file: std::ptr::null(),
                p_datatype: datatype.as_ptr(),
            };
            if StartDocPrinterW(handle, 1, &info as *const _ as *const c_void) == 0 {
                ClosePrinter(handle);
                return Err("StartDocPrinter fallo".to_string());
            }
            if StartPagePrinter(handle) == 0 {
                EndDocPrinter(handle);
                ClosePrinter(handle);
                return Err("StartPagePrinter fallo".to_string());
            }
            let data = zpl.as_bytes();
            let mut written: u32 = 0;
            let ok = WritePrinter(handle, data.as_ptr() as *const c_void, data.len() as u32, &mut written);
            EndPagePrinter(handle);
            EndDocPrinter(handle);
            ClosePrinter(handle);
            if ok == 0 {
                return Err("WritePrinter fallo".to_string());
            }
            if written as usize != data.len() {
                return Err(format!("Escritos {}/{} bytes", written, data.len()));
            }
        }
        Ok(())
    }
}

pub fn send_zpl_usb(printer_name: &str, zpl: &str) -> Value {
    #[cfg(target_os = "windows")]
    {
        match winspool::send_raw(printer_name, zpl) {
            Ok(_) => json!({"ok": true}),
            Err(e) => json!({"ok": false, "error": e}),
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (printer_name, zpl);
        json!({"ok": false, "error": "USB solo disponible en Windows"})
    }
}

pub fn list_printers() -> Value {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let output = std::process::Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "Get-Printer | Select-Object -ExpandProperty Name",
            ])
            .creation_flags(0x08000000)
            .output();
        match output {
            Ok(out) => {
                let text = String::from_utf8_lossy(&out.stdout);
                let printers: Vec<String> = text
                    .lines()
                    .map(|l| l.trim().to_string())
                    .filter(|l| !l.is_empty())
                    .collect();
                json!({"ok": true, "printers": printers})
            }
            Err(e) => json!({"ok": false, "error": format!("{}", e), "printers": []}),
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        json!({"ok": false, "error": "Solo Windows", "printers": []})
    }
}
