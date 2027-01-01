pragma ComponentBehavior: Bound

import QtQuick
import mitsuki 1.0
import "../lib/Framing.js" as Framing

Item {
    id: root

    required property var app
    property string gameId: ""
    property string custom: ""
    property string banner: ""
    property string value: ""

    readonly property bool hasArt: !art.empty
    readonly property int side: Theme.scaled(260)
    readonly property real nudge: 0.02
    readonly property bool centered: {
        const saved = Framing.parse(root.value)
        const initial = Framing.parse("")
        return saved.x === initial.x && saved.y === initial.y && saved.zoom === initial.zoom
    }

    property var _dragged: null
    readonly property var _frame: _dragged || Framing.parse(value)

    signal edited(string value)

    implicitHeight: side

    function _moved(dx, dy) {
        const placed = art.front.placed
        const slide = (at, by, size) => Math.max(0, Math.min(1, at - by / size))
        return Object.assign({}, root._frame, {
            x: slide(root._frame.x, dx, placed.width),
            y: slide(root._frame.y, dy, placed.height)
        })
    }

    function _commit(frame) {
        const tidy = n => Math.round(n * 1000) / 1000
        root.edited(JSON.stringify({ x: tidy(frame.x), y: tidy(frame.y), zoom: tidy(frame.zoom) }))
    }

    Rectangle {
        id: canvas

        property bool moving: false
        readonly property bool navigable: true
        readonly property real navRingRadius: Theme.radius.md
        function navActivate() { moving = !moving }

        width: root.side
        height: root.side
        color: Theme.fieldBg
        clip: true
        layer.enabled: true
        layer.textureSize: Theme.layerTextureSize(width, height, Screen.devicePixelRatio)
        layer.effect: RoundedRectMask { radius: Theme.radius.md }

        onActiveFocusChanged: if (!activeFocus) moving = false
        Keys.onShortcutOverride: (event) => event.accepted = moving && event.key === Qt.Key_Escape
        Keys.onPressed: (event) => {
            event.accepted = moving
            if (!moving) return
            const step = screen.width * root.nudge
            switch (event.key) {
            case Qt.Key_Left: root._commit(root._moved(-step, 0)); break
            case Qt.Key_Right: root._commit(root._moved(step, 0)); break
            case Qt.Key_Up: root._commit(root._moved(0, -step)); break
            case Qt.Key_Down: root._commit(root._moved(0, step)); break
            case Qt.Key_Return:
            case Qt.Key_Enter:
            case Qt.Key_Space:
            case Qt.Key_Escape: moving = false; break
            case Qt.Key_Tab:
            case Qt.Key_Backtab:
                moving = false
                event.accepted = false
                break
            }
        }

        Item {
            id: screen

            readonly property real aspect: Window.height > 0 ? Window.width / Window.height : 16 / 9
            readonly property real longest: canvas.width * 0.64

            anchors.centerIn: parent
            width: Math.round(aspect >= 1 ? longest : longest * aspect)
            height: Math.round(aspect >= 1 ? longest / aspect : longest)

            ShowcaseArt {
                id: art
                anchors.fill: parent
                app: root.app
                gameId: root.gameId
                custom: root.custom
                banner: root.banner
                frame: root._frame
                publisherVideo: false
            }
        }

        Rectangle {
            anchors.centerIn: parent
            width: screen.width + border.width * 2
            height: screen.height + border.width * 2
            color: "transparent"
            border.width: canvas.width
            border.color: Theme.alpha(Theme.surface, 0.7)
        }

        Rectangle {
            anchors.centerIn: parent
            width: screen.width + border.width * 2
            height: screen.height + border.width * 2
            color: "transparent"
            border.width: 2
            border.color: canvas.moving || area.pressed ? Theme.accent : Theme.text
        }

        MouseArea {
            id: area

            property point grabbed

            anchors.fill: parent
            cursorShape: pressed ? Qt.ClosedHandCursor : Qt.OpenHandCursor
            preventStealing: true
            onPressed: (mouse) => grabbed = Qt.point(mouse.x, mouse.y)
            onPositionChanged: (mouse) => {
                root._dragged = root._moved(mouse.x - grabbed.x, mouse.y - grabbed.y)
                grabbed = Qt.point(mouse.x, mouse.y)
            }
            onReleased: {
                if (root._dragged) root._commit(root._dragged)
                root._dragged = null
            }
            onCanceled: root._dragged = null
        }
    }

    Column {
        anchors.left: canvas.right
        anchors.leftMargin: Theme.space.lg
        anchors.right: parent.right
        anchors.verticalCenter: canvas.verticalCenter
        spacing: Theme.space.lg

        Column {
            width: parent.width
            spacing: Theme.space.xs

            FieldLabel { text: SettingLabels.label("meta.showcase_frame") }

            Text {
                width: parent.width
                text: qsTr("drag the art to move it")
                color: Theme.textFaint
                font.pixelSize: Theme.type.body.size
                wrapMode: Text.WordWrap
            }
        }

        Column {
            spacing: Theme.space.xs

            FieldLabel { text: qsTr("Zoom") }

            M3SpinBox {
                from: 25
                to: 200
                stepSize: 5
                suffix: "%"
                value: Math.round(root._frame.zoom * 100)
                onMoved: (percent) => root._commit(Object.assign({}, root._frame, { zoom: percent / 100 }))
            }
        }

        M3Button {
            small: true
            variant: "tonal"
            text: qsTr("Reset")
            enabled: !root.centered
            onClicked: root._commit(Framing.parse(""))
        }
    }
}
