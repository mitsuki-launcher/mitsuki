pragma ComponentBehavior: Bound

import QtQuick
import mitsuki 1.0

Item {
    id: card

    property bool focused: false
    property bool lit: false
    property string title: ""
    property url bannerSource: ""
    property url coverartSource: ""
    property url iconSource: ""
    property bool square: false
    property real titleRoom: 0
    property color tint: Theme.accent
    property real restingWidth: 0
    property real grownWidth: 0
    property real radius: Theme.radius.lg
    property real bleed: 28
    property real brightness: 1
    Behavior on brightness { NumberAnimation { duration: Theme.dur.md; easing.type: Theme.ease.standard } }

    signal focusRequested()
    signal launchRequested()

    property bool _settled: false
    readonly property real _growth: (width - restingWidth) / Math.max(grownWidth - restingWidth, 1)

    width: widthSpring.value
    z: art.ring

    Component.onCompleted: Qt.callLater(() => card._settled = true)

    Spring {
        id: widthSpring
        animated: card._settled
        target: card.focused ? card.grownWidth : card.restingWidth
    }

    ConsoleCardArt {
        id: art
        anchors.fill: parent
        lit: card.lit
        title: card.title
        bannerSource: card.square ? card.coverartSource : card.bannerSource
        coverartSource: card.square ? card.iconSource : card.coverartSource
        expand: card.square ? 0 : card._growth
        contour: card.square
        sourceHeight: card.square ? card.grownWidth : card.height
        tint: card.tint
        radius: card.radius
        bleed: card.bleed
        brightness: card.brightness
    }

    ShadowedText {
        anchors.left: parent.right
        anchors.leftMargin: Theme.space.xl
        y: card.restingWidth + (card.grownWidth - card.restingWidth - height) / 2
        width: Math.min(implicitWidth, card.titleRoom - anchors.leftMargin)
        visible: card.square && opacity > 0
        opacity: Math.min(Math.max(card._growth, 0), 1)
        text: card.title
        elide: Text.ElideRight
        color: Theme.accent
        font.pixelSize: Theme.consoleType.hero.size
        font.weight: Theme.consoleType.hero.weight
    }

    MouseArea {
        anchors.fill: parent
        cursorShape: Qt.PointingHandCursor
        onClicked: card.focusRequested()
        onDoubleClicked: card.launchRequested()
    }
}
