//! Cómo se ve y cómo responde a los dedos. Cada dedo va por su cuenta: al escribir rápido se apoya uno antes de levantar el otro.
use crate::estado::*;
use libilos_ui::ui::*;
use FontWeight::{Medium as M, Regular as R, SemiBold as S};

pub type U = Ui<Act>;
#[cfg(target_os = "linux")]
/// Alto en vertical: barra, cuatro filas y un respiro.
pub const ALTO: f32 = BARRA + 4.0 * FILA + PIE;
const BARRA: f32 = 46.0;
const FILA: f32 = 54.0;
const PIE: f32 = 12.0;

const LETRAS: [&str; 3] = ["qwertyuiop", "asdfghjklñ", "zxcvbnm"];
const SIGNOS: [&str; 3] = ["1234567890", "@#$%&-+()/", "¿?¡!\":;'"];
const MAS: [&str; 3] = ["[]{}<>^~`|", "*_=\\€£°§·¬", "«»“”…–•"];

static VUELTA: Icon = Icon(&libilos_ui::render::path::IconDef { fill: "", cut: "", cut_w: 0.0, stroke: "M19 6v5.500a2.500 2.500 0 0 1-2.500 2.500H5.500M9.500 10l-4 4 4 4", width: 1.9 });
static ALTA: Icon = Icon(&libilos_ui::render::path::IconDef { fill: "", cut: "", cut_w: 0.0, stroke: "M12 4.500l7.500 7.500h-4v6.500h-7V12h-4z", width: 1.9 });

/// Lo de las hojas que se recorren, que usan el dedo único de siempre.
#[derive(Clone)]
pub enum Act {
    Pega(usize),
    Olvida,
    Cierra,
}
#[derive(Clone, PartialEq, Debug)]
enum Que {
    Letra(char),
    Espacio,
    Borra,
    Intro,
    Mayus,
    Hoja(Hoja),
    Sugerida(usize),
    Baja,
}
struct Tecla {
    r: Rect,
    que: Que,
    rot: String,
    icono: Option<Icon>,
    /// 0 letra, 1 apagada, 2 de color, 3 sin fondo.
    tono: u8,
    otras: String,
}
enum Modo {
    Normal,
    /// Otras letras de la misma tecla y cuál está elegida.
    Otras(usize),
    /// Moviendo el cursor con la barra de espacio, desde esta x.
    Cursor(f32),
    /// Borrando sin soltar: desde cuándo y cuándo toca otra vez.
    Repite(f64, f64),
    Hecho,
}
struct Dedo {
    id: i32,
    k: usize,
    x0: f32,
    desde: f64,
    modo: Modo,
}
pub struct Vista {
    pub t: Teclado,
    teclas: Vec<Tecla>,
    dedos: Vec<Dedo>,
    w: f32,
}

/// Las de cada tecla al dejarla pulsada; la primera sale ya elegida.
fn otras(c: char) -> &'static str {
    match c {
        'q' => "1", 'w' => "2", 'e' => "é3ëèê", 'r' => "4", 't' => "5", 'y' => "6", 'u' => "ú7üù", 'i' => "í8ïì", 'o' => "ó9öòô", 'p' => "0",
        'a' => "áàäâª", 'n' => "ñ", 'c' => "ç", 's' => "ß$", '?' => "¿", '!' => "¡", '.' => "…,:;?!", ',' => ";:'\"", '-' => "–_", '$' => "€£¥¢", '/' => "\\", '(' => "[{<", ')' => "]}>", '0' => "°", '1' => "¹½¼", '2' => "²", '3' => "³", _ => "",
    }
}
/// El número que esconde la primera fila, para enseñarlo en la esquina.
fn esquina(c: char) -> Option<char> {
    otras(c).chars().find(|_| LETRAS[0].contains(c)).and_then(|_| otras(c).chars().find(char::is_ascii_digit))
}

impl Vista {
    pub fn new() -> Self {
        Self { t: Teclado::new(), teclas: vec![], dedos: vec![], w: 405.0 }
    }
    fn fila(&self) -> f32 {
        // Con el teléfono acostado o en una pantalla grande, filas bajas para no tapar la app.
        if self.w > 620.0 { 42.0 } else { FILA }
    }
    pub fn alto(&self) -> f32 {
        BARRA + 4.0 * self.fila() + PIE
    }
    #[cfg(target_os = "linux")]
    /// Los dedos van sueltos, menos en las hojas que se recorren.
    pub fn suelto(&self) -> bool {
        self.t.hoja != Hoja::Copiado
    }
    fn oscuro(&self) -> bool {
        match self.t.aj["modo"].as_str() {
            Some("oscuro") => true,
            Some("auto") => noche(),
            _ => false,
        }
    }
    fn tema(&self) -> Theme {
        Theme::of(self.oscuro(), self.t.aj["tono"].as_str().unwrap_or("cobalto"), self.t.aj["contraste"] == "si")
    }
    pub fn fondo(&self) -> BackgroundStyle {
        BackgroundStyle::Solid(if self.t.aj["contraste"] == "si" { if self.oscuro() { [0.0, 0.0, 0.0, 1.0] } else { [1.0; 4] } } else if self.oscuro() { rgb(0x101218, 1.0) } else { rgb(0xDDE2EB, 1.0) })
    }

    // ───────── disposición ─────────

    fn acomoda(&mut self) {
        let (w, h, t) = (self.w, self.fila(), &self.t);
        let m = 5.0;
        let mut v: Vec<Tecla> = vec![];
        let mut pon = |r: Rect, que: Que, rot: &str, icono: Option<Icon>, tono: u8, otras: String| v.push(Tecla { r, que, rot: rot.into(), icono, tono, otras });
        let y = |f: usize| BARRA + f as f32 * h;
        if t.numerico() {
            let ex = t.extras();
            let lado = !ex.is_empty();
            // Tres columnas de números y una de signos y órdenes.
            let (a, b) = ((w - 2.0 * m) * 0.255, (w - 2.0 * m) * 0.235);
            for (i, c) in "123456789".chars().enumerate() {
                pon(Rect::new(m + (i % 3) as f32 * a, y(i / 3), a, h), Que::Letra(c), &c.to_string(), None, 0, String::new());
            }
            pon(Rect::new(m, y(3), a, h), Que::Hoja(Hoja::Signos), "abc", None, 1, String::new());
            pon(Rect::new(m + a, y(3), if lado { a } else { 2.0 * a }, h), Que::Letra('0'), "0", None, 0, String::new());
            if let Some(c) = ex.last() { pon(Rect::new(m + 2.0 * a, y(3), a, h), Que::Letra(*c), &c.to_string(), None, 1, String::new()); }
            let x = m + 3.0 * a;
            for (i, c) in ex.iter().take(ex.len().saturating_sub(1)).enumerate() {
                pon(Rect::new(x, y(i), b, h), Que::Letra(*c), &c.to_string(), None, 1, String::new());
            }
            let dos = ex.len() > 1;
            pon(Rect::new(x, y(if dos { 2 } else { 0 }), b, if dos { h } else { 2.0 * h }), Que::Borra, "Borrar", Some(icons::BACKSPACE), 1, String::new());
            pon(Rect::new(x, y(if dos { 3 } else { 2 }), b, if dos { h } else { 2.0 * h }), Que::Intro, if t.termina() { "Listo" } else { "Intro" }, Some(if t.termina() { icons::CHECK } else { VUELTA }), 2, String::new());
        } else {
            let filas = match t.hoja { Hoja::Signos => SIGNOS, Hoja::Mas => MAS, _ => LETRAS };
            let kw = (w - 2.0 * m) / 10.0;
            let alta = |c: char| if t.mayus == Mayus::No { c.to_string() } else { c.to_uppercase().collect() };
            for (f, l) in filas.iter().enumerate() {
                let n = l.chars().count() as f32;
                let (x0, a) = if f == 2 { (m + kw * 1.5, kw * 7.0 / n) } else { (m, (w - 2.0 * m) / n) };
                for (i, c) in l.chars().enumerate() {
                    pon(Rect::new(x0 + i as f32 * a, y(f), a, h), Que::Letra(c), &alta(c), None, 0, otras(c).chars().map(alta).collect());
                }
            }
            let g = Rect::new(m, y(2), kw * 1.5, h);
            match t.hoja {
                Hoja::Signos => pon(g, Que::Hoja(Hoja::Mas), "{ } =", None, 1, String::new()),
                Hoja::Mas => pon(g, Que::Hoja(Hoja::Signos), "123", None, 1, String::new()),
                _ => pon(g, Que::Mayus, "Mayúsculas", Some(ALTA), if t.mayus == Mayus::No { 1 } else { 2 }, String::new()),
            }
            pon(Rect::new(m + kw * 8.5, y(2), kw * 1.5, h), Que::Borra, "Borrar", Some(icons::BACKSPACE), 1, String::new());
            let letras = t.hoja == Hoja::Letras;
            pon(Rect::new(m, y(3), kw * 1.5, h), Que::Hoja(if letras { Hoja::Signos } else { Hoja::Letras }), if letras { "123" } else { "abc" }, None, 1, String::new());
            let coma = if t.clase == "direccion" { '@' } else { ',' };
            pon(Rect::new(m + kw * 1.5, y(3), kw, h), Que::Letra(coma), &coma.to_string(), None, 1, if coma == '@' { ",_-".into() } else { otras(',').into() });
            pon(Rect::new(m + kw * 2.5, y(3), kw * 4.5, h), Que::Espacio, "español", None, 0, String::new());
            pon(Rect::new(m + kw * 7.0, y(3), kw, h), Que::Letra('.'), ".", None, 1, otras('.').into());
            pon(Rect::new(m + kw * 8.0, y(3), kw * 2.0, h), Que::Intro, if t.termina() { "Listo" } else { "Intro" }, Some(if t.termina() { icons::CHECK } else { VUELTA }), 2, String::new());
        }
        // La barra de arriba: lo copiado, las sugerencias y bajar el teclado.
        let hay = !t.copiados.is_empty();
        let (x0, x1) = (if hay { 52.0 } else { 8.0 }, w - 52.0);
        if hay { pon(Rect::new(4.0, 0.0, 48.0, BARRA), Que::Hoja(Hoja::Copiado), "Lo copiado", Some(icons::COPY), 3, String::new()); }
        let n = t.sugeridas.len().min(3);
        for (i, p) in t.sugeridas.iter().take(3).enumerate() {
            let a = (x1 - x0) / n as f32;
            pon(Rect::new(x0 + i as f32 * a, 0.0, a, BARRA), Que::Sugerida(i), p, None, 3, String::new());
        }
        pon(Rect::new(x1, 0.0, 48.0, BARRA), Que::Baja, "Bajar el teclado", Some(icons::DOWN), 3, String::new());
        self.teclas = v;
    }
    /// La tecla más cercana: entre dos teclas no se pierde el toque.
    fn bajo(&self, x: f32, y: f32) -> Option<usize> {
        let d = |r: &Rect| (r.x - x).max(x - r.right()).max(0.0).hypot((r.y - y).max(y - r.bottom()).max(0.0));
        let barra = y < BARRA;
        self.teclas.iter().enumerate().filter(|(_, k)| (k.r.y < BARRA) == barra).map(|(i, k)| (i, d(&k.r))).filter(|x| x.1 < 30.0).min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0)
    }

    // ───────── dedos ─────────

    pub fn dedo(&mut self, id: i32, p: Pointer, x: f32, y: f32) {
        let ya = self.t.ahora;
        match p {
            Pointer::Down => {
                // El siguiente dedo cierra la letra del anterior: así no se pierden ni se cruzan.
                self.cierra_otros();
                if self.teclas.is_empty() { self.acomoda() }
                let Some(k) = self.bajo(x, y) else { return };
                if self.t.si("vibraTecla") && self.t.aj["vibraTecla"] == "si" { self.t.salen.push(Sale::Vibra) }
                self.dedos.push(Dedo { id, k, x0: x, desde: ya, modo: Modo::Normal });
            }
            Pointer::Move => {
                let Some(i) = self.dedos.iter().position(|d| d.id == id) else { return };
                let (k, w) = (self.dedos[i].k, self.w);
                let d = &mut self.dedos[i];
                let Some(t) = self.teclas.get(k) else { return };
                match &mut d.modo {
                    Modo::Normal if t.que == Que::Espacio && (x - d.x0).abs() > 16.0 => d.modo = Modo::Cursor(x),
                    Modo::Cursor(u) => {
                        while (x - *u).abs() >= 9.0 {
                            let der = x > *u;
                            *u += if der { 9.0 } else { -9.0 };
                            self.t.mueve(der);
                        }
                    }
                    Modo::Otras(s) => *s = elegida(&globo(t, w), t.otras.chars().count(), x),
                    Modo::Normal if matches!(t.que, Que::Letra(_)) => {
                        // Resbalar a la tecla de al lado la cambia, como corrigiendo el dedo.
                        if !t.r.inset(-8.0, -10.0).contains(x, y) {
                            if let Some(n) = self.bajo(x, y).filter(|n| matches!(self.teclas[*n].que, Que::Letra(_))) {
                                let d = &mut self.dedos[i];
                                (d.k, d.desde, d.x0) = (n, ya, x);
                            }
                        }
                    }
                    _ => {}
                }
            }
            Pointer::Up => {
                if let Some(i) = self.dedos.iter().position(|d| d.id == id) {
                    let d = self.dedos.remove(i);
                    self.acaba(d);
                }
            }
            Pointer::Cancel => self.dedos.retain(|d| d.id != id),
        }
    }
    fn cierra_otros(&mut self) {
        let mut l = std::mem::take(&mut self.dedos);
        for d in &mut l {
            if matches!(d.modo, Modo::Normal) && matches!(self.teclas.get(d.k).map(|t| &t.que), Some(Que::Letra(_) | Que::Espacio)) {
                let k = d.k;
                self.acaba(Dedo { id: d.id, k, x0: d.x0, desde: d.desde, modo: Modo::Normal });
                d.modo = Modo::Hecho;
            }
        }
        self.dedos = l;
    }
    fn acaba(&mut self, d: Dedo) {
        let Some(t) = self.teclas.get(d.k) else { return };
        let (que, otra) = (t.que.clone(), if let Modo::Otras(s) = d.modo { t.otras.chars().nth(s) } else { None });
        match (d.modo, que) {
            (Modo::Hecho | Modo::Cursor(_) | Modo::Repite(..), _) => return,
            // La variante ya viene en mayúscula si toca.
            (Modo::Otras(_), _) => if let Some(c) = otra { self.t.escribe(c) },
            (_, Que::Letra(c)) => self.t.escribe(c),
            (_, Que::Espacio) => self.t.escribe(' '),
            (_, Que::Borra) => self.t.borra(),
            (_, Que::Intro) => self.t.intro(),
            (_, Que::Mayus) => self.t.cambia_mayus(),
            (_, Que::Hoja(h)) => {
                // De los números se pasa a las letras cambiando de clase: ahí mandan las de siempre.
                if self.t.numerico() { self.t.clase = "libre".into(); self.t.hoja = Hoja::Letras } else { self.t.hoja = h }
            }
            (_, Que::Sugerida(i)) => if let Some(p) = self.t.sugeridas.get(i).cloned() { self.t.elige(&p) },
            (_, Que::Baja) => self.t.esconder(),
        }
        self.acomoda();
    }
    /// Lo que pasa por dejar el dedo quieto. Devuelve cuándo mirar otra vez.
    pub fn tic(&mut self) -> Option<f64> {
        if !self.t.visible() { self.dedos.clear() }
        let ya = self.t.ahora;
        let (mut borra, mut luego): (Option<bool>, Option<f64>) = (None, self.t.tic());
        let mut pide = |t: f64| luego = Some(luego.map_or(t, |l: f64| l.min(t)).max(0.0));
        for d in &mut self.dedos {
            let Some(t) = self.teclas.get(d.k) else { continue };
            match d.modo {
                Modo::Normal if t.que == Que::Borra || !t.otras.is_empty() => {
                    let falta = d.desde + if t.que == Que::Borra { 0.38 } else { 0.32 } - ya;
                    if falta > 0.0 { pide(falta) } else if t.que == Que::Borra {
                        d.modo = Modo::Repite(ya, ya);
                        pide(0.0);
                    } else {
                        d.modo = Modo::Otras(elegida(&globo(t, self.w), t.otras.chars().count(), t.r.cx()));
                        pide(0.0);
                    }
                }
                Modo::Repite(desde, sig) => {
                    // Primero letra por letra; si se insiste, palabra por palabra.
                    if sig <= ya {
                        let palabras = ya - desde > 1.3;
                        borra = Some(palabras);
                        d.modo = Modo::Repite(desde, ya + if palabras { 0.17 } else { 0.06 });
                    }
                    if let Modo::Repite(_, s) = d.modo { pide(s - ya) }
                }
                _ => {}
            }
        }
        match borra {
            Some(true) => self.t.borra_palabra(),
            Some(false) => self.t.borra(),
            None => {}
        }
        luego
    }

    // ───────── dibujo ─────────

    pub fn recibe(&mut self, o: Out<Act>, _: &mut U) {
        if let Out::Do(a) = o {
            match a {
                Act::Pega(i) => if let Some(t) = self.t.copiados.get(i).cloned() { self.t.pega(&t) },
                Act::Olvida => { self.t.salen.push(Sale::OlvidaCopiados); self.t.hoja = Hoja::Letras }
                Act::Cierra => self.t.hoja = Hoja::Letras,
            }
        }
    }
    pub fn dibuja(&mut self, ui: &mut U) {
        self.w = ui.w;
        let te = self.tema();
        ui.t = te;
        ui.still = self.t.aj["quieto"] == "si";
        if self.t.hoja == Hoja::Copiado { return self.copiado(ui, &te) }
        self.acomoda();
        let osc = te.dark;
        let alto = self.t.aj["contraste"] == "si";
        let (letra, baja) = if osc { (rgb(0x2D313C, 1.0), rgb(0x1D2029, 1.0)) } else { ([1.0; 4], rgb(0xC3CAD7, 1.0)) };
        let borde = if alto { te.text } else if osc { [1.0, 1.0, 1.0, 0.07] } else { [1.0, 1.0, 1.0, 0.7] };
        for (i, k) in self.teclas.iter().enumerate() {
            let p = self.dedos.iter().any(|d| d.k == i && !matches!(d.modo, Modo::Hecho));
            let hu = ui.anim_with(id("k", i), if p { 1.0 } else { 0.0 }, if p { 0.06 } else { 0.22 }, 1.0).clamp(0.0, 1.0);
            let b = k.r.inset(2.7, 3.7);
            let tinta = if k.tono == 2 { te.on_accent } else { te.text };
            if k.tono < 3 {
                let base = match k.tono { 0 => letra, 1 => baja, _ => te.accent };
                let base = mix(base, if osc { [1.0; 4] } else { rgb(0x6B7A99, 1.0) }, hu * 0.28);
                let mut s = Shape::new(b, 12.0, base).border(borde, if alto { 1.5 } else { 0.8 });
                if !osc && k.tono == 0 { s = s.shadow(Shadow { blur: 3.0, alpha: 0.14, dy: 1.0 }) }
                ui.dl.shape(s);
            } else if hu > 0.01 {
                ui.dl.shape(Shape::new(b, 14.0, [te.text[0], te.text[1], te.text[2], 0.10 * hu]));
            }
            if let Some(g) = k.icono {
                ui.dl.glyph(Rect::around(b.cx(), b.cy(), if k.tono == 3 { 20.0 } else { 22.0 }), g, if k.tono == 3 { te.muted } else { tinta });
                // La línea de abajo dice que las mayúsculas quedaron fijas.
                if k.que == Que::Mayus && self.t.mayus == Mayus::Fija {
                    ui.dl.shape(Shape::new(Rect::new(b.cx() - 7.0, b.cy() + 12.5, 14.0, 2.2), 1.2, tinta));
                }
                continue;
            }
            let (s, f, c) = match &k.que {
                Que::Letra(_) => (if self.t.numerico() { 26.0 } else { 23.0 }, M, tinta),
                Que::Espacio => (14.0, R, te.muted),
                Que::Sugerida(_) => (17.0, M, tinta),
                _ => (16.0, S, tinta),
            };
            ui.dl.label(b.x + 2.0, b.cy() - line_height(s) * 0.5, b.w - 4.0, k.rot.as_str(), s, f, TextAlign::Center, c);
            if let Que::Letra(l) = k.que {
                if let Some(e) = esquina(l).filter(|_| self.t.hoja == Hoja::Letras && !self.t.numerico()) {
                    ui.dl.label(b.right() - 13.0, b.y + 2.0, 10.0, e.to_string(), 9.5, M, TextAlign::Center, te.muted);
                }
            }
            if matches!(k.que, Que::Sugerida(j) if j > 0) {
                ui.dl.shape(Shape::new(Rect::new(k.r.x - 0.5, BARRA * 0.5 - 10.0, 1.0, 20.0), 0.0, [te.text[0], te.text[1], te.text[2], 0.16]));
            }
        }
        // Encima de todo, la letra bajo el dedo o las que esconde.
        for d in &self.dedos {
            let Some(k) = self.teclas.get(d.k) else { continue };
            let sombra = Shadow { alpha: if osc { 0.5 } else { 0.22 }, ..Shadow::SOFT };
            match d.modo {
                Modo::Otras(s) => {
                    let g = globo(k, self.w);
                    ui.dl.shape(Shape::new(g, 16.0, if osc { rgb(0x3A3F4D, 1.0) } else { [1.0; 4] }).border(borde, 0.8).shadow(sombra));
                    let a = g.w / k.otras.chars().count() as f32;
                    for (i, c) in k.otras.chars().enumerate() {
                        let z = Rect::new(g.x + i as f32 * a, g.y, a, g.h).inset(3.0, 3.0);
                        if i == s { ui.dl.shape(Shape::new(z, 13.0, te.accent)); }
                        ui.dl.label(z.x, z.cy() - line_height(24.0) * 0.5, z.w, c.to_string(), 24.0, M, TextAlign::Center, if i == s { te.on_accent } else { te.text });
                    }
                }
                // En una contraseña la letra no se enseña en grande.
                Modo::Normal if matches!(k.que, Que::Letra(_)) && !self.t.secreto() && !self.t.numerico() => {
                    let w = k.r.w.clamp(46.0, 60.0);
                    let g = Rect::new((k.r.cx() - w * 0.5).clamp(3.0, self.w - w - 3.0), (k.r.y - 50.0).max(1.0), w, 52.0);
                    ui.dl.shape(Shape::new(g, 15.0, if osc { rgb(0x454B5B, 1.0) } else { [1.0; 4] }).border(borde, 0.8).shadow(sombra));
                    ui.dl.label(g.x, g.cy() - line_height(29.0) * 0.5, g.w, k.rot.as_str(), 29.0, M, TextAlign::Center, te.text);
                }
                _ => {}
            }
        }
    }
    fn copiado(&mut self, ui: &mut U, te: &Theme) {
        self.teclas.clear();
        let (w, h) = (ui.w, ui.h);
        let hu = ui.tap(id("cierra", 0), Rect::new(4.0, 0.0, 48.0, BARRA), Act::Cierra);
        ui.dl.glyph(Rect::around(28.0, BARRA * 0.5, 20.0 - 2.0 * hu), icons::BACK, te.text);
        ui.dl.label(58.0, BARRA * 0.5 - line_height(17.0) * 0.5, w - 180.0, "Lo copiado", 17.0, S, TextAlign::Left, te.text);
        let b = Rect::new(w - 118.0, 6.0, 110.0, BARRA - 12.0);
        let hu = ui.tap(id("olvida", 0), b, Act::Olvida);
        ui.dl.shape(Shape::new(b, b.h * 0.5, mix(te.field, te.text, 0.06 + 0.12 * hu)));
        ui.dl.label(b.x, b.cy() - line_height(14.0) * 0.5, b.w, "Borrar todo", 14.0, M, TextAlign::Center, te.text);
        let z = Rect::new(0.0, BARRA, w, h - BARRA);
        let (fila, n) = (56.0, self.t.copiados.len());
        let y = z.y + 2.0 - ui.scroll(id("copiados", 0), z, n as f32 * fila + PIE + 4.0);
        ui.dl.push_clip(z);
        for (i, t) in self.t.copiados.iter().enumerate() {
            let r = Rect::new(8.0, y + i as f32 * fila, w - 16.0, fila - 6.0);
            if r.bottom() < z.y || r.y > z.bottom() { continue }
            let hu = ui.tap(id("copia", i), r, Act::Pega(i));
            ui.dl.shape(Shape::new(r, 15.0, mix(te.card, te.text, 0.10 * hu)));
            let l: String = t.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(120).collect();
            ui.dl.label(r.x + 15.0, r.cy() - line_height(16.0) * 0.5, r.w - 30.0, l, 16.0, R, TextAlign::Left, te.text);
        }
        ui.dl.pop_clip();
    }
}
/// Dónde van las otras letras de una tecla.
fn globo(k: &Tecla, w: f32) -> Rect {
    let n = k.otras.chars().count() as f32;
    let a = (n * 44.0 + 6.0).min(w - 8.0);
    // La primera queda sobre el dedo; si no cabe hacia la derecha, se recorre.
    Rect::new((k.r.cx() - 25.0).clamp(4.0, (w - a - 4.0).max(4.0)), (k.r.y - 54.0).max(1.0), a, 52.0)
}
fn elegida(g: &Rect, n: usize, x: f32) -> usize {
    (((x - g.x) / g.w * n as f32).max(0.0) as usize).min(n.saturating_sub(1))
}
#[cfg(target_os = "linux")]
fn noche() -> bool {
    // SAFETY: localtime_r llena la estructura que se le da.
    let h = unsafe {
        let (t, mut m) = (libc::time(std::ptr::null_mut()), std::mem::zeroed());
        libc::localtime_r(&t, &mut m);
        m.tm_hour
    };
    !(7..19).contains(&h)
}
#[cfg(not(target_os = "linux"))]
fn noche() -> bool {
    false
}

/// Solo para la Mac: fotos con datos de muestra.
#[cfg(not(target_os = "linux"))]
pub fn muestra() {
    use serde_json::json;
    struct Foto(Vista);
    impl Screen for Foto {
        type Act = Act;
        fn background(&self) -> BackgroundStyle { self.0.fondo() }
        fn draw(&mut self, ui: &mut U) { self.0.t.ahora = ui.now; self.0.tic(); self.0.dibuja(ui) }
        fn on(&mut self, o: Out<Act>, ui: &mut U) { self.0.recibe(o, ui) }
    }
    let v: Vec<String> = std::env::args().skip(1).collect();
    for n in &v[1..] {
        let ancho = if n.contains("acostado") { 900.0 } else { 405.0 };
        let mut f = Foto(Vista::new());
        f.0.w = ancho;
        let t = &mut f.0.t;
        t.mensaje(&json!({"t": "ajustes", "v": {"modo": if n.contains("claro") { "claro" } else { "oscuro" }}}));
        let clase = ["pin", "telefono", "clave", "direccion", "numero"].into_iter().find(|c| n.contains(c)).unwrap_or("texto");
        t.mensaje(&json!({"t": "teclado", "v": true, "clase": clase, "mayus": n.contains("mayus")}));
        if clase == "texto" {
            t.mensaje(&json!({"t": "copiados", "v": ["Nos vemos a las 5 en la entrada del parque", "https://libilos.org", "443 123 4567"]}));
            for c in "maña".chars() { t.escribe(c) }
            t.mensaje(&json!({"t": "sugiere", "de": "maña", "v": ["mañana", "mañanas", "maña"]}));
        }
        if n.contains("signos") { t.hoja = Hoja::Signos }
        if n.contains("mas") { t.hoja = Hoja::Mas }
        if n.contains("copiado") { t.hoja = Hoja::Copiado }
        if n.contains("fija") { t.mayus = Mayus::Fija }
        f.0.acomoda();
        let punto = |f: &Foto, c: char| f.0.teclas.iter().find(|k| k.que == Que::Letra(c)).map(|k| (k.r.cx(), k.r.cy())).unwrap_or_default();
        if n.contains("pulsa") { let p = punto(&f, 'g'); f.0.dedo(1, Pointer::Down, p.0, p.1) }
        if n.contains("otras") { let p = punto(&f, 'e'); f.0.dedo(1, Pointer::Down, p.0, p.1) }
        let k = 1080.0 / 405.0;
        let mut r = Renderer::headless((ancho * k) as u32, (f.0.alto() * k) as u32).expect("Sin gráficos");
        shoot(&mut f, &mut U::new(), &mut r, k, if n.contains("pulsa") { 0.2 } else { 0.8 }, &format!("{}/{n}.png", v[0]));
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use serde_json::json;
    fn v(clase: &str) -> Vista {
        let mut v = Vista::new();
        v.t.ahora = 5.0;
        v.t.mensaje(&json!({"t": "teclado", "v": true, "clase": clase, "mayus": false}));
        v.t.salen.clear();
        v.acomoda();
        v
    }
    fn en(v: &Vista, q: &Que) -> (f32, f32) {
        let r = v.teclas.iter().find(|k| k.que == *q).unwrap_or_else(|| panic!("{q:?}")).r;
        (r.cx(), r.cy())
    }
    fn baja(v: &mut Vista, d: i32, q: Que) { let p = en(v, &q); v.dedo(d, Pointer::Down, p.0, p.1) }
    fn sube(v: &mut Vista, d: i32) { v.dedo(d, Pointer::Up, 0.0, 0.0) }
    fn texto(v: &Vista) -> String {
        v.t.salen.iter().filter_map(|s| if let Sale::Texto(t) = s { Some(t.as_str()) } else { None }).collect()
    }
    #[test]
    fn dos_dedos() {
        let mut t = v("texto");
        // El segundo se apoya antes de levantar el primero, y se levantan al revés.
        baja(&mut t, 1, Que::Letra('h'));
        baja(&mut t, 2, Que::Letra('o'));
        sube(&mut t, 2);
        sube(&mut t, 1);
        baja(&mut t, 1, Que::Espacio);
        baja(&mut t, 2, Que::Letra('a'));
        sube(&mut t, 1);
        sube(&mut t, 2);
        assert_eq!(texto(&t), "ho a");
    }
    #[test]
    fn mayuscula_con_otro_dedo() {
        let mut t = v("texto");
        baja(&mut t, 1, Que::Mayus);
        sube(&mut t, 1);
        baja(&mut t, 1, Que::Letra('m'));
        baja(&mut t, 2, Que::Letra('e'));
        sube(&mut t, 1);
        sube(&mut t, 2);
        assert_eq!(texto(&t), "Me");
    }
    #[test]
    fn otras_letras() {
        let mut t = v("texto");
        let p = en(&t, &Que::Letra('e'));
        t.dedo(1, Pointer::Down, p.0, p.1);
        t.t.ahora += 0.5;
        t.tic();
        t.dedo(1, Pointer::Move, p.0 + 2.0, p.1);
        sube(&mut t, 1);
        t.dedo(1, Pointer::Down, p.0, p.1);
        t.t.ahora += 0.5;
        t.tic();
        t.dedo(1, Pointer::Move, p.0 + 46.0, p.1);
        sube(&mut t, 1);
        assert_eq!(texto(&t), "é3");
    }
    #[test]
    fn borrar_sostenido_y_cursor() {
        let mut t = v("texto");
        "una larga".chars().for_each(|c| t.t.escribe(c));
        t.t.salen.clear();
        baja(&mut t, 1, Que::Borra);
        for _ in 0..40 { t.t.ahora += 0.05; t.tic(); }
        sube(&mut t, 1);
        assert!(t.t.salen.iter().filter(|s| matches!(s, Sale::Borrar)).count() > 9);
        t.t.salen.clear();
        let p = en(&t, &Que::Espacio);
        t.dedo(1, Pointer::Down, p.0, p.1);
        for i in 1..8 { t.dedo(1, Pointer::Move, p.0 - 8.0 * i as f32, p.1) }
        sube(&mut t, 1);
        assert!(t.t.salen.iter().all(|s| *s == Sale::Mueve(false)) && t.t.salen.len() > 2, "{:?}", t.t.salen);
    }
    #[test]
    fn numeros_y_huecos() {
        for c in ["digitos", "pin", "numero", "telefono", "fecha", "hora", "fechahora", "texto", "clave"] {
            for w in [360.0, 405.0, 900.0] {
                let mut t = v(c);
                t.w = w;
                t.acomoda();
                // Nada se encima ni se sale.
                for (i, a) in t.teclas.iter().enumerate() {
                    assert!(a.r.x >= 0.0 && a.r.right() <= w + 0.1 && a.r.bottom() <= t.alto() + 0.1, "{c} {w} {:?}", a.que);
                    for b in &t.teclas[i + 1..] {
                        let z = a.r.intersect(&b.r);
                        assert!(z.w < 0.1 || z.h < 0.1, "{c}: {:?} y {:?}", a.que, b.que);
                    }
                }
                let mut y = BARRA + 3.0;
                while y < t.alto() - PIE {
                    let mut x = 1.0;
                    while x < w { assert!(t.bajo(x, y).is_some(), "{c} {w}: hueco en {x},{y}"); x += 7.0 }
                    y += 9.0;
                }
            }
        }
        let mut t = v("pin");
        baja(&mut t, 1, Que::Letra('7'));
        sube(&mut t, 1);
        baja(&mut t, 1, Que::Hoja(Hoja::Signos));
        sube(&mut t, 1);
        assert!(texto(&t) == "7" && t.teclas.iter().any(|k| k.que == Que::Letra('q')));
    }
}
