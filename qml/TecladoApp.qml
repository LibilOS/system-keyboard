import QtQuick
import QtQuick.Window
import "."

// Ventana independiente del teclado sobre las apps del sistema.
// Reserva su sitio (exclusiveZone) para que las apps nativas se encojan y no queden tapadas.
Window {
    id: w
    objectName: "teclado"
    color: Tema.teclado
    visible: !bloqueado && Teclado.externo && (!suprimido || Teclado.pedido)
    property bool bloqueado: false
    property bool suprimido: false
    readonly property int alto: Math.round(vista.height * Screen.width / 393)

    function avisarEstado() {
        nucleo.orden({ o: "estado", activo: Teclado.activo, visible: w.visible })
    }
    onVisibleChanged: avisarEstado()
    Connections { target: Teclado; function onActivoChanged() { w.avisarEstado() } }
    Binding { target: Teclado; property: "cerrado"; value: w.bloqueado }

    Timer { id: tecladoFin; interval: 150; onTriggered: Teclado.soltar() }

    Connections {
        target: nucleo
        function onEvento(m) {
            switch (m.t) {
            case "ajustes": Tema.cargar(m.v); break
            case "sugiere": if (m.de === Teclado.palabra) Teclado.sugeridas = m.v; break
            case "copiados": Teclado.copiados = m.v; if (!m.v.length) Teclado.verCopiados = false; break
            case "teclado": if (m.v) { tecladoFin.stop(); Teclado.abrirFuera(m, !w.bloqueado) } else tecladoFin.restart(); break
            case "clase": Teclado.aplicarClase(m); break
            case "mostrar": if (!w.bloqueado) Teclado.sacar(); break
            case "ocultar": Teclado.esconder(); break
            case "bloqueo": w.bloqueado = !!m.v; if (w.bloqueado) Teclado.esconder(); break
            case "suprimido": w.suprimido = !!m.v; break
            }
        }
    }

    TecladoVista { id: vista; siempre: true; width: 393; scale: w.width / 393; transformOrigin: Item.TopLeft }

    Component.onCompleted: {
        nucleo.capa(w, w.alto)
        avisarEstado()
    }
}
