//! Servicio D-Bus del teclado (`org.libilos.Teclado` en `/org/libilos/Teclado`).
//! Coordina visibilidad manual, bloqueo y supresión con `libilos-shell`.
use crate::{nucleo::emitir, palabras};
use serde_json::json;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use zbus::blocking::Connection;

const NOMBRE: &str = "org.libilos.Teclado";
const RUTA: &str = "/org/libilos/Teclado";

static BLOQUEADO: AtomicBool = AtomicBool::new(false);
static ACTIVO: AtomicBool = AtomicBool::new(false);
static VISIBLE: AtomicBool = AtomicBool::new(false);
static BUS: OnceLock<Connection> = OnceLock::new();

/// Comprueba tanto el estado avisado por la Shell como el archivo centinela de sesión bloqueada.
pub fn bloqueado() -> bool {
    if BLOQUEADO.load(Ordering::Relaxed) {
        return true;
    }
    std::env::var_os("XDG_RUNTIME_DIR")
        .map(|d| PathBuf::from(d).join("libilos-cerrado").exists())
        .unwrap_or(false)
}

pub fn publicar_estado(activo: bool, visible: bool) {
    let antes_a = ACTIVO.swap(activo, Ordering::SeqCst);
    let antes_v = VISIBLE.swap(visible, Ordering::SeqCst);
    if antes_a == activo && antes_v == visible {
        return;
    }
    if let Some(c) = BUS.get() {
        let _ = c.emit_signal(None::<&str>, RUTA, NOMBRE, "EstadoCambiado", &(activo, visible));
    }
}

struct Bus;

#[zbus::interface(name = "org.libilos.Teclado")]
impl Bus {
    fn mostrar(&self) {
        if !bloqueado() {
            emitir(json!({"t": "mostrar"}));
        }
    }
    fn ocultar(&self) {
        emitir(json!({"t": "ocultar"}));
    }
    /// La app dejó de tener dónde escribir.
    fn soltar(&self) {
        emitir(json!({"t": "soltar"}));
    }
    fn fijar_bloqueo(&self, v: bool) {
        BLOQUEADO.store(v, Ordering::SeqCst);
        emitir(json!({"t": "bloqueo", "v": v}));
    }
    fn fijar_suprimido(&self, v: bool) {
        emitir(json!({"t": "suprimido", "v": v}));
    }
    fn olvidar_palabras(&self) {
        palabras::olvidar();
    }
    fn olvidar_copiados(&self) {
        palabras::olvidar_copiados();
    }
    #[zbus(property)]
    fn activo(&self) -> bool {
        ACTIVO.load(Ordering::SeqCst)
    }
    #[zbus(property)]
    fn visible(&self) -> bool {
        VISIBLE.load(Ordering::SeqCst)
    }
    #[zbus(signal)]
    async fn estado_cambiado(s: &zbus::object_server::SignalEmitter<'_>, activo: bool, visible: bool) -> zbus::Result<()>;
}

pub fn vigilar() {
    match zbus::blocking::connection::Builder::session()
        .and_then(|b| b.name(NOMBRE))
        .and_then(|b| b.serve_at(RUTA, Bus))
        .and_then(|b| b.build())
    {
        Ok(c) => {
            let _ = BUS.set(c);
            loop {
                std::thread::park();
            }
        }
        Err(e) => eprintln!("libilos-keyboard: sin D-Bus ({NOMBRE}): {e}"),
    }
}
