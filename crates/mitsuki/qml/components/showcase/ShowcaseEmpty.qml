pragma ComponentBehavior: Bound

import QtQuick
import mitsuki 1.0

EmptyState {
    id: root

    required property ShowcaseBackground background
    property bool shown: true

    visible: opacity > 0
    opacity: shown && background.empty ? 1 : 0
    text: qsTr("this game has no showcase art!")
    hint: qsTr("add a banner or a background in its settings")

    artComponent: Component {
        BlindfoldSpirit { animated: root.background.playing && root.background.onScreen }
    }

    Behavior on opacity {
        NumberAnimation { duration: Theme.dur.lg; easing.type: Theme.ease.standard }
    }
}
