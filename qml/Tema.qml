pragma Singleton
import QtQuick
import "datos.js" as Datos

// Paleta y escala compartidas con los ajustes del usuario (~/.config/libilos/shell.json).
QtObject {
    id: t
    readonly property var fabrica: ({ modo: "claro", tono: "cobalto", transp: 0, texto: "normal", contraste: "no" })
    property var a: fabrica
    function cargar(v) { a = Object.assign({}, fabrica, v) }
    property int reloj: new Date().getHours()
    readonly property bool oscuro: a.modo === "oscuro" || (a.modo === "auto" && (reloj >= 19 || reloj < 7))
    readonly property bool alto: a.contraste === "si"
    readonly property var p: {
        const b = Object.assign({}, (Datos.PALETAS[a.tono] || Datos.PALETAS.cobalto)[oscuro ? 1 : 0])
        if (alto) Object.assign(b, oscuro
            ? { ink: "#FFFFFF", muted: "#FFFFFF", card: "#000000", on: "#FFFFFF", onFg: "#000000", kbBg: "#000000", kp: "#2A2A2A", ka: "#000000", edge: "#FFFFFF" }
            : { ink: "#000000", muted: "#000000", card: "#FFFFFF", on: "#000000", onFg: "#FFFFFF", kbBg: "#C9C9C9", kp: "#FFFFFF", ka: "#EDEDED", edge: "#000000" })
        return b
    }
    readonly property color texto: p.ink
    readonly property color suave: !alto && a.transp > 10 ? p.ink : p.muted
    readonly property color tarjeta: p.card
    readonly property color encendido: p.on
    readonly property color sobreEncendido: p.onFg
    readonly property color teclado: p.kbBg
    readonly property color tecla: p.kp
    readonly property color teclaAlt: p.ka
    readonly property color borde: p.edge
    readonly property int linea: alto ? 2 : 0
    readonly property real escala: ({ normal: 1, grande: 1.2, enorme: 1.5 })[a.texto] || 1
    function f(x) { const k = escala - 1; return Math.round(x + k * (x <= 18 ? x : x < 48 ? 18 * (1 - (x - 18) / 30) : 0)) }
}
