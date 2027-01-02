//! Conexión con las apps: el teclado es su método de entrada (input-method-v2).
//! Lo que se escribe pasa directo a la app; no se guarda ni se registra.
use serde_json::json;
use std::fs::{self, File};
use std::io::Write;
use std::os::fd::AsFd;
use std::sync::{atomic::{AtomicU64, Ordering}, Mutex};
use std::time::{Duration, Instant};
use wayland_client::globals::{registry_queue_init, GlobalListContents};
use wayland_client::protocol::{wl_keyboard::KeymapFormat, wl_registry::WlRegistry, wl_seat::{self, WlSeat}};
use wayland_client::{delegate_noop, Connection, Dispatch, QueueHandle, WEnum};
use wayland_protocols_misc::zwp_input_method_v2::client::{zwp_input_method_manager_v2::ZwpInputMethodManagerV2, zwp_input_method_v2::{self as metodo, ZwpInputMethodV2}};
use wayland_protocols_misc::zwp_virtual_keyboard_v1::client::{zwp_virtual_keyboard_manager_v1::ZwpVirtualKeyboardManagerV1, zwp_virtual_keyboard_v1::ZwpVirtualKeyboardV1};

/// Solo las teclas que no son texto. Código evdev = código xkb - 8.
const MAPA: &str = "xkb_keymap {
xkb_keycodes \"libilos\" { minimum = 8; maximum = 255; <BKSP> = 22; <RTRN> = 36; <LEFT> = 113; <RGHT> = 114; };
xkb_types \"libilos\" { include \"complete\" };
xkb_compatibility \"libilos\" { include \"complete\" };
xkb_symbols \"libilos\" { key <BKSP> { [ BackSpace ] }; key <RTRN> { [ Return ] }; key <LEFT> { [ Left ] }; key <RGHT> { [ Right ] }; };
};\0";

struct Mando {
    con: Connection,
    metodo: ZwpInputMethodV2,
    teclas: ZwpVirtualKeyboardV1,
    serie: u32,
    activo: bool,
    /// La app cuenta qué hay antes del cursor, y cuánto mide su última letra.
    antes_cursor: u32,
    desde: Instant,
}
static MANDO: Mutex<Option<Mando>> = Mutex::new(None);
/// Evita parpadeos al cerrar el teclado cuando una app (p. ej. Android) reacomoda su ventana al abrirlo.
static GENERACION: AtomicU64 = AtomicU64::new(0);

#[derive(Default)]
struct E {
    activo: bool,
    pedido: bool,
    cambio_tipo: bool,
    /// La app dijo qué clase de campo es. Qt pide escribir al abrir una ventana aunque no haya ninguno, y entonces no lo dice.
    tipo: bool,
    pista: u32,
    uso: u32,
    vacio: bool,
    antes_cursor: u32,
    /// Lo último antes del cursor, si cambió.
    antes: Option<String>,
}
impl Dispatch<WlRegistry, GlobalListContents> for E {
    fn event(_: &mut Self, _: &WlRegistry, _: <WlRegistry as wayland_client::Proxy>::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}
impl Dispatch<WlSeat, ()> for E {
    fn event(_: &mut Self, _: &WlSeat, _: wl_seat::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
}
delegate_noop!(E: ZwpInputMethodManagerV2);
delegate_noop!(E: ZwpVirtualKeyboardManagerV1);
delegate_noop!(E: ZwpVirtualKeyboardV1);

fn numero<T: Into<u32>>(v: WEnum<T>) -> u32 {
    v.into()
}
/// Qué clase de campo es, según lo que declara la app (text-input-v3).
fn clase(pista: u32, uso: u32) -> &'static str {
    match uso {
        2 => "digitos",
        3 => "numero",
        4 => "telefono",
        9 => "pin",
        10 => "fecha",
        11 => "hora",
        12 => "fechahora",
        _ if uso == 8 || pista & 0xC0 != 0 => "clave",
        5 | 6 => "direccion",
        _ => "texto",
    }
}
impl Dispatch<ZwpInputMethodV2, ()> for E {
    fn event(s: &mut Self, _: &ZwpInputMethodV2, e: metodo::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match e {
            metodo::Event::Activate => *s = E { activo: true, pedido: true, vacio: true, ..E::default() },
            metodo::Event::Deactivate => (s.activo, s.pedido) = (false, true),
            metodo::Event::SurroundingText { text, cursor, .. } => {
                s.vacio = cursor == 0;
                let t = text.get(..(cursor as usize).min(text.len())).unwrap_or("");
                s.antes_cursor = t.chars().next_back().map_or(0, |c| c.len_utf8() as u32);
                s.antes = Some(t.chars().rev().take(60).collect::<Vec<_>>().into_iter().rev().collect());
            }
            metodo::Event::ContentType { hint, purpose } => {
                s.tipo = true;
                let (p, u) = (numero(hint), numero(purpose));
                if (s.pista, s.uso) != (p, u) {
                    (s.pista, s.uso) = (p, u);
                    s.cambio_tipo = true;
                }
            }
            metodo::Event::Done => {
                if let Some(m) = MANDO.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
                    m.serie = m.serie.wrapping_add(1);
                    m.activo = s.activo;
                    m.antes_cursor = s.antes_cursor;
                }
                let cambio = std::mem::take(&mut s.cambio_tipo);
                if s.activo && !s.tipo {
                    // Todavía no hay campo: se espera a que lo diga, o a que la app pida el teclado.
                } else if std::mem::take(&mut s.pedido) {
                    let c = clase(s.pista, s.uso);
                    // Sin estas señales el campo es un nombre de usuario, una búsqueda…: no se corrige ni se aprende.
                    let (mayus, corrige, vacio) = (c == "texto" && s.pista & 4 != 0, s.pista & 3 != 0, s.vacio);
                    let g = GENERACION.fetch_add(1, Ordering::SeqCst) + 1;
                    if s.activo {
                        crate::nucleo::emitir(json!({"t": "teclado", "v": true, "clase": c, "mayus": mayus, "corrige": corrige, "vacio": vacio}));
                    } else {
                        crate::nucleo::hilo("teclado-cerrar", move || {
                            std::thread::sleep(Duration::from_millis(350));
                            if GENERACION.load(Ordering::SeqCst) == g {
                                crate::nucleo::emitir(json!({"t": "teclado", "v": false, "clase": c, "mayus": false}));
                            }
                        });
                    }
                } else if cambio && s.activo {
                    let c = clase(s.pista, s.uso);
                    // Sin estas señales el campo es un nombre de usuario, una búsqueda…: no se corrige ni se aprende.
                    let (mayus, corrige, vacio) = (c == "texto" && s.pista & 4 != 0, s.pista & 3 != 0, s.vacio);
                    crate::nucleo::emitir(json!({"t": "clase", "clase": c, "mayus": mayus, "corrige": corrige, "vacio": vacio}));
                }
                // Solo del texto corriente: lo que hay en una clave o un número no sale de aquí.
                if let Some(t) = s.antes.take().filter(|_| s.activo && clase(s.pista, s.uso) == "texto") {
                    crate::nucleo::emitir(json!({"t": "antes", "v": t}));
                }
            }
            metodo::Event::Unavailable => eprintln!("libilos-keyboard: ya hay otro teclado en pantalla"),
            _ => {}
        }
    }
}

pub fn vigilar() {
    if let Err(e) = seguir() {
        eprintln!("libilos-keyboard: sin teclado para las apps: {e}");
    }
}
fn seguir() -> Result<(), Box<dyn std::error::Error>> {
    let c = Connection::connect_to_env()?;
    let (g, mut cola) = registry_queue_init::<E>(&c)?;
    let q = cola.handle();
    let asiento: WlSeat = g.bind(&q, 1..=1, ())?;
    let gm: ZwpInputMethodManagerV2 = g.bind(&q, 1..=1, ())?;
    let gt: ZwpVirtualKeyboardManagerV1 = g.bind(&q, 1..=1, ())?;
    let teclas = gt.create_virtual_keyboard(&asiento, &q, ());
    let ruta = std::path::Path::new(&std::env::var("XDG_RUNTIME_DIR")?).join(format!("libilos-teclas-{}", std::process::id()));
    let _ = fs::remove_file(&ruta);
    let mut a = File::options().read(true).write(true).create_new(true).open(&ruta)?;
    fs::remove_file(&ruta)?;
    a.write_all(MAPA.as_bytes())?;
    teclas.keymap(KeymapFormat::XkbV1 as u32, a.as_fd(), MAPA.len() as u32);
    let metodo = gm.get_input_method(&asiento, &q, ());
    *MANDO.lock().unwrap_or_else(|e| e.into_inner()) = Some(Mando { con: c.clone(), metodo, teclas, serie: 0, activo: false, antes_cursor: 0, desde: Instant::now() });
    let mut e = E::default();
    loop {
        cola.blocking_dispatch(&mut e)?;
    }
}

fn con(f: impl FnOnce(&Mando)) {
    if let Some(m) = MANDO.lock().unwrap_or_else(|e| e.into_inner()).as_ref().filter(|m| m.activo) {
        f(m);
        let _ = m.con.flush();
    }
}
pub fn escribir(t: &str) {
    con(|m| {
        m.metodo.commit_string(t.into());
        m.metodo.commit(m.serie);
    });
}
/// Quita `viejo`, que está justo antes del cursor, y pone `nuevo` de un solo golpe si la app cuenta su texto.
pub fn cambiar(viejo: &str, nuevo: &str) {
    con(|m| {
        if m.antes_cursor > 0 {
            m.metodo.delete_surrounding_text(viejo.len() as u32, 0);
        } else {
            viejo.chars().for_each(|_| pulsa(m, 14));
        }
        if !nuevo.is_empty() {
            m.metodo.commit_string(nuevo.into());
        }
        m.metodo.commit(m.serie);
    });
}
/// Borrar usa `delete_surrounding_text` cuando la app expone el texto (estándar Wayland IME,
/// necesario en Android/Droidloom) y cae a tecla virtual en apps que no reportan entorno.
pub fn borrar() {
    con(|m| {
        if m.antes_cursor > 0 {
            m.metodo.delete_surrounding_text(m.antes_cursor, 0);
            m.metodo.commit(m.serie);
        } else {
            pulsa(m, 14);
        }
    });
}
fn pulsa(m: &Mando, k: u32) {
    let t = m.desde.elapsed().as_millis() as u32;
    m.teclas.key(t, k, 1);
    m.teclas.key(t + 1, k, 0);
}
/// Intro o una flecha, por su código.
pub fn tecla(k: u32) {
    con(|m| pulsa(m, k));
}
