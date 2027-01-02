//! Teclado en pantalla de LibilOS, sobre libilos-ui.
mod estado;
mod vista;
#[cfg(target_os = "linux")]
mod ajustes;
#[cfg(target_os = "linux")]
mod nucleo;
#[cfg(target_os = "linux")]
mod palabras;
#[cfg(target_os = "linux")]
mod servicio;
#[cfg(target_os = "linux")]
mod teclado;

#[cfg(target_os = "linux")]
fn main() {
    use libilos_ui::ui::*;
    use libilos_ui::wayland::layer::{self, Key, Show, Spec};
    use vista::{Act, Vista};

    struct Capa(Vista);
    impl Capa {
        fn suelta(&mut self) {
            self.0.t.salen.drain(..).for_each(nucleo::sale);
        }
    }
    impl layer::Shell for Capa {
        type Act = Act;
        fn message(&mut self, m: String) {
            if let Ok(v) = serde_json::from_str(&m) {
                self.0.t.mensaje(&v);
            }
            self.suelta();
        }
        fn clock(&mut self, now: f64) {
            self.0.t.ahora = now;
        }
        fn tick(&mut self, _: f64) -> Option<f64> {
            let r = self.0.tic();
            self.suelta();
            r
        }
        fn show(&self, _: usize) -> Show {
            Show { visible: self.0.t.visible(), height: self.0.alto() as u32, ..Default::default() }
        }
        fn opaque(&self, _: usize) -> bool {
            true
        }
        fn raw(&self, _: usize) -> bool {
            self.0.suelto()
        }
        fn touch(&mut self, _: usize, dedo: i32, p: Pointer, x: f32, y: f32) {
            self.0.dedo(dedo, p, x, y);
            self.suelta();
        }
        fn background(&self, _: usize) -> BackgroundStyle {
            self.0.fondo()
        }
        fn draw(&mut self, _: usize, ui: &mut Ui<Act>) {
            self.0.dibuja(ui);
        }
        fn on(&mut self, _: usize, o: Out<Act>, ui: &mut Ui<Act>) {
            self.0.recibe(o, ui);
            self.suelta();
        }
        fn key(&mut self, _: Key, _: &mut Ui<Act>) {}
    }
    unsafe {
        libc::mallopt(libc::M_MMAP_THRESHOLD, 256 * 1024);
        libc::mallopt(libc::M_TRIM_THRESHOLD, 512 * 1024);
        libc::mallopt(libc::M_ARENA_MAX, 2);
    }
    let r = layer::run_with(vec![Spec { name: "teclado", top: false, bottom: true, height: vista::ALTO as u32, exclusive: 1, level: Default::default() }], |p| {
        nucleo::iniciar(Box::new(move |m| p.send(m)));
        Capa(Vista::new())
    });
    if let Err(e) = r {
        eprintln!("libilos-keyboard: {e}");
    }
    // Los hilos no se detienen solos.
    unsafe { libc::_exit(1) }
}

#[cfg(not(target_os = "linux"))]
fn main() {
    vista::muestra();
}
