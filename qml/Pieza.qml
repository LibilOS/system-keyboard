import QtQuick
import "."
Rectangle {
    property real r: 26
    topLeftRadius: r; topRightRadius: r; bottomRightRadius: r; bottomLeftRadius: Math.round(r * 0.33)
    color: Tema.tarjeta
    border.width: Tema.linea; border.color: Tema.borde
}
