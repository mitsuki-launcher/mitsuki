import QtQuick
import mitsuki 1.0

Text {
    property bool active: false

    color: active ? Theme.accent : Theme.textMuted
    font.pixelSize: Theme.type.body.size
    font.weight: Theme.weight.medium

    Behavior on color {
        ColorAnimation { duration: Theme.dur.xs }
    }
}
