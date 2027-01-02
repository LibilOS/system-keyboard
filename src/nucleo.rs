//! Lo que corre fuera de la interfaz: el compositor (input-method-v2 / virtual-keyboard-v1), la Shell (D-Bus),
//! las sugerencias y lo copiado. Habla con ella por mensajes.
use crate::{ajustes, estado::Sale, palabras, servicio, teclado};
use serde_json::{json, Value};
use std::sync::{mpsc, OnceLock};

type Aviso = Box<dyn Fn(String) + Send + Sync>;
static SALIDA: OnceLock<Aviso> = OnceLock::new();
static LENTAS: OnceLock<mpsc::Sender<Sale>> = OnceLock::new();

/// Envía un mensaje a la interfaz desde cualquier hilo.
pub fn emitir(v: Value) {
    if let Some(f) = SALIDA.get() {
        f(v.to_string());
    }
}
/// Ejecuta en segundo plano; un fallo nunca detiene la interfaz.
pub fn hilo(nombre: &str, f: impl FnOnce() + Send + 'static) {
    let _ = std::thread::Builder::new().name(nombre.into()).spawn(f);
}
pub fn iniciar(f: Aviso) {
    if SALIDA.set(f).is_err() {
        return;
    }
    let (tx, rx) = mpsc::channel();
    let _ = LENTAS.set(tx);
    emitir(json!({"t": "ajustes", "v": ajustes::leer()}));
    emitir(json!({"t": "bloqueo", "v": servicio::bloqueado()}));
    hilo("ajustes", ajustes::vigilar);
    hilo("teclado", teclado::vigilar);
    hilo("copiado", palabras::vigilar);
    hilo("servicio", servicio::vigilar);
    // Uno solo para lo que puede tardar: respeta el orden y no crea un hilo por tecla.
    hilo("aparte", move || {
        for s in rx {
            match s {
                Sale::Sugiere(p) => palabras::pedir(&p),
                Sale::Aprende(p) => palabras::aprender(&p),
                Sale::OlvidaCopiados => palabras::olvidar_copiados(),
                Sale::Vibra => libilos_kit::vibra::toque(),
                Sale::Estado(a, v) => servicio::publicar_estado(a, v),
                _ => {}
            }
        }
    });
}
/// Las letras salen en orden y sin esperar turno.
pub fn sale(s: Sale) {
    let escribe = matches!(s, Sale::Texto(_) | Sale::Cambia(..) | Sale::Borrar | Sale::Intro | Sale::Mueve(_));
    if escribe && servicio::bloqueado() {
        return;
    }
    match s {
        Sale::Texto(t) => teclado::escribir(&t),
        Sale::Cambia(a, b) => teclado::cambiar(&a, &b),
        Sale::Borrar => teclado::borrar(),
        Sale::Intro => teclado::tecla(28),
        Sale::Mueve(d) => teclado::tecla(if d { 106 } else { 105 }),
        s => {
            if let Some(t) = LENTAS.get() { let _ = t.send(s); }
        }
    }
}
