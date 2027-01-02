//! Lo que el teclado sabe y decide. No dibuja ni habla con el sistema: deja en `salen` lo que hay que hacer, en orden.
use serde_json::Value;

/// Lo que sale hacia la app o hacia los hilos del sistema.
#[derive(Clone, Debug, PartialEq)]
pub enum Sale {
    Texto(String),
    /// Quita lo primero, que está justo antes del cursor, y pone lo segundo.
    Cambia(String, String),
    Borrar,
    Intro,
    Mueve(bool),
    Vibra,
    Sugiere(String),
    Aprende(String),
    OlvidaCopiados,
    /// Hay un campo en uso, y el teclado se ve.
    Estado(bool, bool),
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hoja {
    Letras,
    Signos,
    Mas,
    Copiado,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mayus {
    No,
    Una,
    Fija,
}

#[derive(Default)]
struct Ultima {
    /// Lo que se corrigió solo: (puesto, escrito). Borrar en seguida lo devuelve.
    corregida: Option<(String, String)>,
    espacio: f64,
    mayus: f64,
    tecla: f64,
}

pub struct Teclado {
    pub ahora: f64,
    pub aj: Value,
    pub externo: bool,
    pub activo: bool,
    pub pedido: bool,
    pub bloqueado: bool,
    pub suprimido: bool,
    pub clase: String,
    pub hoja: Hoja,
    pub mayus: Mayus,
    frases: bool,
    /// El campo pide ayuda para escribir: es texto de verdad, no un nombre de usuario.
    redacta: bool,
    /// Lo escrito justo antes del cursor: lo último que se tecleó o lo que la app dijo.
    antes: String,
    pendiente: Option<String>,
    pub sugeridas: Vec<String>,
    corrige: Option<(String, String)>,
    /// La que se deshizo: no se vuelve a corregir.
    respeta: String,
    pub copiados: Vec<String>,
    /// El cierre espera un momento: al pasar de un campo a otro no debe parpadear.
    cierra: Option<f64>,
    ult: Ultima,
    pub salen: Vec<Sale>,
}

fn es_letra(c: char) -> bool {
    c.is_alphabetic()
}
/// La palabra que se está escribiendo.
fn palabra(t: &str) -> &str {
    let i = t.char_indices().rev().take_while(|x| es_letra(x.1)).last().map_or(t.len(), |x| x.0);
    &t[i..]
}
/// ¿Empieza aquí una frase?
fn empieza(t: &str) -> bool {
    let r = t.trim_end_matches(' ');
    r.is_empty() || r.ends_with('\n') || (r.len() < t.len() && r.ends_with(['.', '!', '?', '…']))
}

impl Teclado {
    pub fn new() -> Self {
        Self { ahora: 0.0, aj: Value::Null, externo: false, activo: false, pedido: false, bloqueado: false, suprimido: false, clase: "texto".into(), hoja: Hoja::Letras, mayus: Mayus::No, frases: false, redacta: false, antes: String::new(), pendiente: None, sugeridas: vec![], corrige: None, respeta: String::new(), copiados: vec![], cierra: None, ult: Ultima::default(), salen: vec![] }
    }
    pub fn si(&self, k: &str) -> bool {
        self.aj[k] != "no"
    }
    pub fn visible(&self) -> bool {
        !self.bloqueado && self.externo && (!self.suprimido || self.pedido)
    }
    pub fn numerico(&self) -> bool {
        self.hoja == Hoja::Letras && matches!(self.clase.as_str(), "digitos" | "pin" | "numero" | "telefono" | "fecha" | "hora" | "fechahora")
    }
    /// Las teclas a los lados de los números, según lo que se pide.
    pub fn extras(&self) -> &'static [char] {
        match self.clase.as_str() {
            "numero" => &['-', ',', '.'],
            "telefono" => &['+', '*', '#'],
            "fecha" => &['-', '.', '/'],
            "hora" => &[':'],
            "fechahora" => &['/', ':', '-'],
            _ => &[],
        }
    }
    /// Lo escrito no debe verse en grande, ni sugerirse, ni aprenderse.
    pub fn secreto(&self) -> bool {
        matches!(self.clase.as_str(), "clave" | "pin")
    }
    fn corriente(&self) -> bool {
        self.clase == "texto"
    }
    fn avisa(&mut self, antes: (bool, bool)) {
        let e = (self.activo, self.visible());
        if e != antes {
            self.salen.push(Sale::Estado(e.0, e.1));
        }
    }
    pub fn mensaje(&mut self, m: &Value) {
        let era = (self.activo, self.visible());
        let si = m["v"].as_bool().unwrap_or(false);
        match m["t"].as_str().unwrap_or("") {
            "ajustes" => self.aj = m["v"].clone(),
            "sugiere" if m["de"] == palabra(&self.antes) => {
                self.sugeridas = m["v"].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(Into::into)).collect();
                self.corrige = m["corrige"].as_str().filter(|_| m["de"] != self.respeta.as_str()).map(|c| (palabra(&self.antes).to_string(), c.to_string()));
            }
            "copiados" => {
                self.copiados = m["v"].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(Into::into)).collect();
                if self.copiados.is_empty() && self.hoja == Hoja::Copiado { self.hoja = Hoja::Letras }
            }
            "teclado" if si => {
                self.cierra = None;
                self.clase(m);
                (self.activo, self.externo) = (true, !self.bloqueado);
            }
            "teclado" => self.cierra = Some(self.ahora + 0.15),
            "clase" => self.clase(m),
            "antes" if self.corriente() => self.pendiente = m["v"].as_str().map(Into::into),
            "mostrar" if !self.bloqueado => (self.activo, self.externo, self.pedido, self.cierra) = (true, true, true, None),
            "ocultar" => self.esconder(),
            "soltar" => {
                self.activo = false;
                self.esconder();
            }
            "bloqueo" => {
                self.bloqueado = si;
                if si { self.esconder() }
            }
            "suprimido" => self.suprimido = si,
            _ => {}
        }
        self.avisa(era);
    }
    fn clase(&mut self, m: &Value) {
        self.clase = m["clase"].as_str().unwrap_or("texto").into();
        self.hoja = Hoja::Letras;
        self.frases = m["mayus"] == true;
        self.redacta = m["corrige"] == true;
        self.mayus = if self.frases && m["vacio"] != false && self.si("teclaMayus") { Mayus::Una } else { Mayus::No };
        self.pendiente = None;
        self.pone_antes(String::new());
    }
    pub fn esconder(&mut self) {
        let era = (self.activo, self.visible());
        (self.externo, self.pedido, self.hoja) = (false, false, Hoja::Letras);
        self.pone_antes(String::new());
        self.avisa(era);
    }
    /// Devuelve en cuántos segundos hay algo pendiente.
    pub fn tic(&mut self) -> Option<f64> {
        let era = (self.activo, self.visible());
        if self.cierra.is_some_and(|t| t <= self.ahora) {
            self.cierra = None;
            (self.externo, self.activo, self.pedido, self.clase) = (false, false, false, "texto".into());
            self.hoja = Hoja::Letras;
            self.pone_antes(String::new());
        }
        // Mientras se teclea manda lo tecleado: lo que cuenta la app llega un poco tarde.
        let quieta = self.ult.tecla + 0.3;
        if self.pendiente.is_some() && quieta <= self.ahora {
            let t = self.pendiente.take().unwrap_or_default();
            if t != self.antes {
                if self.frases && self.si("teclaMayus") && self.mayus != Mayus::Fija {
                    self.mayus = if empieza(&t) { Mayus::Una } else { Mayus::No };
                }
                self.ult.corregida = None;
                self.pone_antes(t);
            }
        }
        self.avisa(era);
        [self.cierra, self.pendiente.as_ref().map(|_| quieta)].into_iter().flatten().reduce(f64::min).map(|t| (t - self.ahora).max(0.0))
    }
    fn ayuda(&self) -> bool {
        self.externo && self.corriente() && self.si("teclaSugiere")
    }
    fn pone_antes(&mut self, t: String) {
        let vieja = palabra(&self.antes).to_string();
        // Basta con el final: nunca se guarda el texto entero.
        let i = t.char_indices().rev().nth(60).map_or(0, |x| x.0);
        self.antes = t[i..].into();
        let p = palabra(&self.antes).to_string();
        if p != vieja {
            self.corrige = None;
            if p.chars().count() > 1 && self.ayuda() {
                self.salen.push(Sale::Sugiere(p));
            } else {
                self.sugeridas.clear();
            }
        }
    }
    fn pone(&mut self, t: &str) {
        let termina = palabra(&self.antes).to_string();
        self.salen.push(Sale::Texto(t.into()));
        let n = self.antes.clone() + t;
        self.pone_antes(n);
        if palabra(&self.antes).is_empty() && termina.chars().count() > 2 && self.ayuda() && self.redacta {
            self.salen.push(Sale::Aprende(termina));
        }
    }
    fn cambia(&mut self, viejo: &str, nuevo: &str) {
        self.salen.push(Sale::Cambia(viejo.into(), nuevo.into()));
        let n = self.antes.strip_suffix(viejo).unwrap_or("").to_string() + nuevo;
        self.pone_antes(n);
    }
    pub fn escribe(&mut self, c: char) {
        self.ult.tecla = self.ahora;
        self.pendiente = None;
        self.ult.corregida = None;
        if c == ' ' {
            return self.espacio();
        }
        let y: String = if self.mayus != Mayus::No { c.to_uppercase().collect() } else { c.into() };
        self.pone(&y);
        if self.mayus == Mayus::Una { self.mayus = Mayus::No }
    }
    fn espacio(&mut self) {
        let doble = self.ahora - self.ult.espacio < 0.5;
        self.ult.espacio = self.ahora;
        let b: Vec<char> = self.antes.chars().rev().take(2).collect();
        if doble && self.frases && self.si("teclaPunto") && b.first() == Some(&' ') && b.get(1).is_some_and(|c| c.is_alphanumeric() || ")]»”\"".contains(*c)) {
            self.ult.espacio = 0.0;
            self.cambia(" ", ". ");
        } else if let Some((p, c)) = self.corrige.take().filter(|x| x.0 == palabra(&self.antes) && self.ayuda() && self.redacta && self.si("teclaCorrige")) {
            self.salen.push(Sale::Aprende(c.clone()));
            self.cambia(&p, &format!("{c} "));
            self.ult.corregida = Some((format!("{c} "), p));
        } else {
            self.pone(" ");
        }
        // Tras un signo suelto se vuelve a las letras; tras un número no, que suele seguir otro.
        if matches!(self.hoja, Hoja::Signos | Hoja::Mas) && !b.first().is_some_and(|c| c.is_ascii_digit()) { self.hoja = Hoja::Letras }
        if self.frases && self.si("teclaMayus") && self.mayus == Mayus::No && empieza(&self.antes) { self.mayus = Mayus::Una }
    }
    pub fn borra(&mut self) {
        self.ult.tecla = self.ahora;
        self.pendiente = None;
        if let Some((puesto, escrito)) = self.ult.corregida.take() {
            self.respeta.clone_from(&escrito);
            self.salen.push(Sale::Aprende(escrito.clone()));
            return self.cambia(&puesto, &escrito);
        }
        self.salen.push(Sale::Borrar);
        let mut t = self.antes.clone();
        t.pop();
        self.pone_antes(t);
    }
    /// Borra hasta el comienzo de la palabra anterior.
    pub fn borra_palabra(&mut self) {
        self.ult.corregida = None;
        let t = self.antes.trim_end();
        let i = t.rfind(char::is_whitespace).map_or(0, |i| i + t[i..].chars().next().map_or(1, char::len_utf8));
        let v = self.antes[i..].to_string();
        if v.is_empty() { self.borra() } else {
            self.ult.tecla = self.ahora;
            self.cambia(&v, "");
        }
    }
    /// En una clave, un número o una dirección, aceptar es terminar: palomita, y el teclado se va. En un texto es cambiar de línea.
    pub fn termina(&self) -> bool {
        !self.corriente()
    }
    pub fn intro(&mut self) {
        self.ult.tecla = self.ahora;
        self.ult.corregida = None;
        self.salen.push(Sale::Intro);
        self.pone_antes(String::new());
        if self.frases && self.si("teclaMayus") && self.mayus == Mayus::No { self.mayus = Mayus::Una }
        if self.termina() { self.esconder() }
    }
    pub fn mueve(&mut self, derecha: bool) {
        self.ult.tecla = self.ahora;
        self.ult.corregida = None;
        self.salen.push(Sale::Mueve(derecha));
        self.pone_antes(String::new());
    }
    /// Una vez, una mayúscula; dos seguidas, fijas; otra, ninguna.
    pub fn cambia_mayus(&mut self) {
        let doble = self.ahora - self.ult.mayus < 0.35;
        self.ult.mayus = self.ahora;
        self.mayus = match self.mayus {
            Mayus::No => Mayus::Una,
            Mayus::Una if doble => Mayus::Fija,
            _ => Mayus::No,
        };
    }
    pub fn elige(&mut self, t: &str) {
        self.ult.tecla = self.ahora;
        let p = palabra(&self.antes).to_string();
        self.cambia(&p, &format!("{t} "));
        if self.redacta { self.salen.push(Sale::Aprende(t.into())) }
        if self.mayus == Mayus::Una { self.mayus = Mayus::No }
    }
    pub fn pega(&mut self, t: &str) {
        self.ult.tecla = self.ahora;
        self.salen.push(Sale::Texto(t.into()));
        self.pone_antes(t.into());
        self.hoja = Hoja::Letras;
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use serde_json::json;
    fn listo(clase: &str, mayus: bool) -> Teclado {
        let mut t = Teclado::new();
        t.ahora = 10.0;
        t.mensaje(&json!({"t": "ajustes", "v": {}}));
        t.mensaje(&json!({"t": "teclado", "v": true, "clase": clase, "mayus": mayus, "corrige": true}));
        t.salen.clear();
        t
    }
    /// Lo que vería la app.
    fn campo(t: &Teclado) -> String {
        let mut s = String::new();
        for x in &t.salen {
            match x {
                Sale::Texto(y) => s += y,
                Sale::Cambia(a, b) => { assert!(s.ends_with(a), "«{s}» no acaba en «{a}»"); s.truncate(s.len() - a.len()); s += b }
                Sale::Borrar => { s.pop(); }
                _ => {}
            }
        }
        s
    }
    fn teclea(t: &mut Teclado, x: &str) {
        for c in x.chars() { t.ahora += 0.6; t.escribe(c) }
    }
    #[test]
    fn frases() {
        let mut t = listo("texto", true);
        teclea(&mut t, "hola. bien");
        assert_eq!(campo(&t), "Hola. Bien");
        t.ahora += 1.0;
        t.escribe(' ');
        t.ahora += 0.2;
        t.escribe(' ');
        teclea(&mut t, "si");
        assert_eq!(campo(&t), "Hola. Bien. Si");
    }
    #[test]
    fn corrige_y_deshace() {
        let mut t = listo("texto", false);
        teclea(&mut t, "telefono");
        t.mensaje(&json!({"t": "sugiere", "de": "telefono", "v": ["teléfono"], "corrige": "teléfono"}));
        teclea(&mut t, " ");
        assert_eq!(campo(&t), "teléfono ");
        t.borra();
        assert_eq!(campo(&t), "telefono");
        t.mensaje(&json!({"t": "sugiere", "de": "telefono", "v": ["teléfono"], "corrige": "teléfono"}));
        teclea(&mut t, " ");
        assert_eq!(campo(&t), "telefono ", "lo que se deshizo no se vuelve a corregir");
        // Una respuesta atrasada no cambia otra palabra.
        teclea(&mut t, "ma");
        t.mensaje(&json!({"t": "sugiere", "de": "telefono", "v": ["x"], "corrige": "x"}));
        assert!(t.sugeridas.is_empty());
    }
    #[test]
    fn nombre_de_usuario() {
        let mut t = listo("texto", false);
        t.mensaje(&json!({"t": "clase", "clase": "texto", "mayus": false, "corrige": false}));
        teclea(&mut t, "telefono");
        t.mensaje(&json!({"t": "sugiere", "de": "telefono", "v": ["teléfono"], "corrige": "teléfono"}));
        teclea(&mut t, " ");
        assert_eq!(campo(&t), "telefono ");
        assert!(!t.salen.iter().any(|s| matches!(s, Sale::Aprende(_))));
    }
    #[test]
    fn claves() {
        let mut t = listo("clave", false);
        teclea(&mut t, "casa larga");
        assert!(t.salen.iter().all(|x| matches!(x, Sale::Texto(_))), "{:?}", t.salen);
    }
    #[test]
    fn borrar_palabras() {
        let mut t = listo("texto", false);
        teclea(&mut t, "una mañana ");
        t.borra_palabra();
        assert_eq!(campo(&t), "una ");
        t.borra_palabra();
        t.borra_palabra();
        assert_eq!(campo(&t), "");
    }
    #[test]
    fn la_app_manda_al_quedar_quieto() {
        let mut t = listo("texto", true);
        teclea(&mut t, "ho");
        t.mensaje(&json!({"t": "antes", "v": "H"}));
        assert_eq!(t.tic().map(|x| x > 0.0), Some(true));
        assert_eq!(palabra(&t.antes), "Ho");
        t.ahora += 0.5;
        t.tic();
        assert_eq!(palabra(&t.antes), "H");
        t.elige("Hola");
        assert_eq!(t.salen.iter().rev().nth(1), Some(&Sale::Cambia("H".into(), "Hola ".into())));
    }
    #[test]
    fn se_ve() {
        let mut t = listo("texto", false);
        assert!(t.visible());
        t.mensaje(&json!({"t": "teclado", "v": false}));
        t.tic();
        assert!(t.visible(), "espera por si es otro campo");
        t.ahora += 0.2;
        t.tic();
        assert!(!t.visible() && t.salen.last() == Some(&Sale::Estado(false, false)));
        t.mensaje(&json!({"t": "bloqueo", "v": true}));
        t.mensaje(&json!({"t": "mostrar"}));
        assert!(!t.visible());
    }
    #[test]
    fn la_palomita_termina() {
        let mut t = listo("clave", false);
        t.intro();
        assert!(!t.visible() && t.salen.contains(&Sale::Intro));
        t.mensaje(&json!({"t": "teclado", "v": true, "clase": "clave"}));
        assert!(t.visible(), "otro campo lo vuelve a pedir");
        let mut t = listo("texto", false);
        t.intro();
        assert!(t.visible());
    }
    #[test]
    fn la_app_lo_suelta() {
        let mut t = listo("texto", false);
        t.mensaje(&json!({"t": "ocultar"}));
        assert!(t.activo && !t.visible(), "escondido se puede volver a pedir");
        t.mensaje(&json!({"t": "mostrar"}));
        t.mensaje(&json!({"t": "soltar"}));
        assert!(!t.activo && !t.visible());
        t.mensaje(&json!({"t": "mostrar"}));
        assert!(t.activo && t.visible());
    }
    #[test]
    fn mayusculas() {
        let mut t = listo("texto", false);
        t.cambia_mayus();
        t.escribe('a');
        t.escribe('b');
        t.ahora += 1.0;
        t.cambia_mayus();
        t.ahora += 0.1;
        t.cambia_mayus();
        t.escribe('c');
        t.escribe('d');
        assert_eq!((campo(&t).as_str(), t.mayus), ("AbCD", Mayus::Fija));
    }
}
