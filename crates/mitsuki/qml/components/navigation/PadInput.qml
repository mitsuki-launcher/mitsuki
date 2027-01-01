import QtQuick
import mitsuki 1.0

GamepadBridge {
    synthesizeKeys: true
    onStickScrollChanged: ScrollStick.amount = stickScroll
    Component.onCompleted: start()
}
