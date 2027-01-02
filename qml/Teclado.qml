pragma Singleton
import QtQuick
import "."

// Estado del teclado independiente. Escribe en la app activa vía input-method-v2.
QtObject {
    property bool externo: false
    property bool activo: false          // la app tiene un campo de texto en uso
    property bool pedido: false          // lo sacó la persona con el botón
    function sacar() { externo = true; pedido = true }
    function soltar() { externo = false; activo = false; pedido = false; numerico = false; clase = "texto" }
    property int mayus: 0
    property bool frases: false
    property string clase: "texto"
    property bool numerico: false
    property bool simbolos: false
    function esNumerico(c) {
        return c === "digitos" || c === "pin" || c === "numero" || c === "telefono" || c === "fecha" || c === "hora" || c === "fechahora"
    }
    function aplicarClase(m) {
        clase = m.clase || "texto"
        numerico = esNumerico(clase)
        simbolos = false
        mayus = m.mayus && Tema.a.teclaMayus !== "no" ? 1 : 0
        frases = !!m.mayus
        corriente = clase === "texto"
        palabra = ""
        rastro = ""
    }
    function abrirFuera(m, mostrar) {
        aplicarClase(m)
        externo = mostrar !== false
        activo = true
    }
    function esconder() { externo = false; pedido = false; verCopiados = false }
    // En apps externas no se ve el texto: se recuerdan las dos últimas teclas.
    property string rastro: ""
    property string palabra: ""
    property var sugeridas: []
    property var copiados: []
    property bool verCopiados: false
    property bool cerrado: false
    readonly property bool pega: copiados.length > 0 && !cerrado
    readonly property bool barra: ayuda || pega
    readonly property bool ayuda: externo && !cerrado && corriente && Tema.a.teclaSugiere !== "no"
    property bool corriente: false
    onPalabraChanged: if (palabra.length > 1 && ayuda) nucleo.orden({ o: "sugerir", v: palabra }); else sugeridas = []
    onExternoChanged: { palabra = ""; verCopiados = false }
    function sigue(y) { if (y.length && y.toLowerCase() !== y.toUpperCase()) palabra += y; else { if (palabra.length > 2 && ayuda) nucleo.orden({ o: "aprender", v: palabra }); palabra = "" } }
    function elegir(t) { for (let i = [...palabra].length; i > 0; i--) quitar(); poner(t + " "); if (ayuda) nucleo.orden({ o: "aprender", v: t }); palabra = ""; rastro = t.slice(-1) + " "; mayus = 0 }
    function pegar(t) { poner(t); palabra = ""; rastro = t.slice(-2); verCopiados = false }
    function poner(y) { if (externo) nucleo.orden({ o: "texto", v: y }) }
    function quitar() { if (externo) nucleo.orden({ o: "tecla", v: "borrar" }) }
    property real espacio: 0
    function escribir(x) {
        if (!externo) return
        const libre = frases, t = Date.now()
        if (x === " " && libre && Tema.a.teclaPunto !== "no" && t - espacio < 500 && /[^\s.,;:!?¡¿] $/.test(rastro)) { borrar(); espacio = 0; escribir("."); escribir(" "); return }
        espacio = x === " " ? t : 0
        const y = mayus ? x.toLocaleUpperCase() : x
        nucleo.orden({ o: "texto", v: y })
        rastro = (rastro + y).slice(-2)
        sigue(y)
        if (mayus === 1) mayus = 0
        if (libre && Tema.a.teclaMayus !== "no" && mayus === 0 && /[.!?] $/.test(rastro)) mayus = 1
    }
    function borrar() { palabra = [...palabra].slice(0, -1).join(""); rastro = rastro.slice(0, -1); if (externo) nucleo.orden({ o: "tecla", v: "borrar" }) }
    function listo() { if (externo) nucleo.orden({ o: "tecla", v: "intro" }) }
}
