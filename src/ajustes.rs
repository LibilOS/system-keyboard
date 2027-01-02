//! Lectura y vigilancia de las preferencias del usuario para el teclado y tema.
use serde_json::{json, Value};
use std::{fs, path::PathBuf, time::Duration};

fn archivo() -> PathBuf {
    libilos_kit::config().join("shell.json")
}

pub fn leer() -> Value {
    match libilos_kit::leer_json(&archivo()) {
        v if v.is_object() => v,
        _ => json!({}),
    }
}

pub fn vigilar() {
    let mut antes = None;
    loop {
        let m = fs::metadata(archivo()).and_then(|m| m.modified()).ok();
        if antes != Some(m) {
            antes = Some(m);
            crate::nucleo::emitir(json!({"t": "ajustes", "v": leer()}));
        }
        std::thread::sleep(Duration::from_millis(700));
    }
}
