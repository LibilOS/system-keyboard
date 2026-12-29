//! Núcleo del teclado independiente de LibilOS.
//! Habla con el compositor (input-method-v2 / virtual-keyboard-v1) y con la Shell (D-Bus).
mod ajustes;
mod palabras;
mod servicio;
mod teclado;

use serde_json::{json, Value};
use std::ffi::{c_char, c_void, CStr, CString};
use std::sync::OnceLock;

type Aviso = extern "C" fn(*mut c_void, *const c_char);
struct Salida {
    f: Aviso,
    ctx: usize,
}
static SALIDA: OnceLock<Salida> = OnceLock::new();

/// Envía un mensaje JSON a la interfaz QML desde cualquier hilo.
pub fn emitir(v: Value) {
    if let (Some(s), Ok(c)) = (SALIDA.get(), CString::new(v.to_string())) {
        (s.f)(s.ctx as *mut c_void, c.as_ptr());
    }
}

/// Ejecuta en segundo plano; un fallo nunca detiene la interfaz.
pub fn hilo(nombre: &str, f: impl FnOnce() + Send + 'static) {
    let _ = std::thread::Builder::new().name(nombre.into()).spawn(f);
}

/// # Safety
/// `f` debe seguir siendo válida mientras viva el proceso y aceptar llamadas desde otros hilos.
#[no_mangle]
pub unsafe extern "C" fn libilos_teclado_iniciar(f: Aviso, ctx: *mut c_void) {
    if SALIDA.set(Salida { f, ctx: ctx as usize }).is_err() {
        return;
    }
    emitir(json!({"t": "ajustes", "v": ajustes::leer()}));
    emitir(json!({"t": "bloqueo", "v": servicio::bloqueado()}));
    hilo("ajustes", ajustes::vigilar);
    hilo("teclado", teclado::vigilar);
    hilo("copiado", palabras::vigilar);
    hilo("servicio", servicio::vigilar);
}

/// # Safety
/// `texto` debe ser una cadena UTF-8 terminada en cero.
#[no_mangle]
pub unsafe extern "C" fn libilos_teclado_orden(texto: *const c_char) {
    let Ok(t) = CStr::from_ptr(texto).to_str() else { return };
    let Ok(v) = serde_json::from_str::<Value>(t) else { return };
    // Las letras van en orden y sin esperar turno.
    if let Some(o @ ("texto" | "tecla")) = v["o"].as_str() {
        if servicio::bloqueado() {
            return;
        }
        let x = v["v"].as_str().unwrap_or_default();
        match o {
            "texto" => teclado::escribir(x),
            _ => teclado::tecla(x),
        }
        return;
    }
    hilo("orden", move || ejecutar(v));
}

fn ejecutar(v: Value) {
    let s = |k: &str| v[k].as_str().unwrap_or_default().to_string();
    let b = |k: &str| v[k].as_bool().unwrap_or(false);
    match s("o").as_str() {
        "sugerir" => palabras::pedir(&s("v")),
        "aprender" => palabras::aprender(&s("v")),
        "olvidar_palabras" => palabras::olvidar(),
        "olvidar_copiados" => palabras::olvidar_copiados(),
        "vibrar_tecla" => {
            std::thread::spawn(libilos_kit::vibra::toque);
        }
        "estado" => servicio::publicar_estado(b("activo"), b("visible")),
        otra => eprintln!("libilos-keyboard: orden desconocida: {otra}"),
    }
}
