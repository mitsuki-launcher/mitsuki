pragma ComponentBehavior: Bound

import QtQuick
import mitsuki 1.0

Rectangle {
    id: bar

    property bool searchExpanded: false
    property bool downloadsActive: false
    property bool storesAvailable: true
    property bool drawAvailable: true
    property string avatar: ""
    readonly property string searchText: searchField.text
    readonly property Item searchInput: searchField
    readonly property Item searchButton: searchIcon
    readonly property real inset: 6

    signal searchSubmitted()
    signal searchClosed()
    signal searchClicked()
    signal storeClicked()
    signal downloadsClicked()
    signal quickSettingsClicked()
    signal addClicked()
    signal drawClicked()
    signal appIconClicked()
    signal powerClicked()

    function openSearch() {
        if (!searchExpanded) searchExpanded = true
    }

    function toggleSearch() {
        if (searchExpanded) {
            searchField.text = ""
            searchField.focus = false
            searchExpanded = false
            searchClosed()
        } else {
            searchExpanded = true
            searchField.forceActiveFocus()
        }
    }

    function submitSearch() {
        searchSubmitted()
        searchField.focus = false
    }

    implicitWidth: items.implicitWidth + inset * 2
    implicitHeight: items.implicitHeight + inset * 2
    radius: Theme.radius.md + inset
    color: Theme.surface

    Row {
        id: items
        anchors.centerIn: parent
        spacing: 8

        ConsoleIconButton {
            visible: bar.drawAvailable
            icon: "casino"
            hints: [{ button: "south", label: qsTr("Draw a fortune") }]
            onClicked: bar.drawClicked()
        }

        ConsoleIconButton {
            icon: "tune"
            hints: [{ button: "south", label: qsTr("Quick settings") }]
            onClicked: bar.quickSettingsClicked()
        }

        ConsoleIconButton {
            icon: "download"
            active: bar.downloadsActive
            hints: [{ button: "south", label: qsTr("Downloads") }]
            onClicked: bar.downloadsClicked()

            Rectangle {
                anchors.bottom: parent.bottom
                anchors.bottomMargin: 5
                anchors.horizontalCenter: parent.horizontalCenter
                width: 14
                height: 3
                radius: height / 2
                color: Theme.accent
                visible: bar.downloadsActive
            }
        }

        ConsoleIconButton {
            visible: bar.storesAvailable
            icon: "storefront"
            hints: [{ button: "south", label: qsTr("Store") }]
            onClicked: bar.storeClicked()
        }

        Rectangle {
            id: searchBox
            width: bar.searchExpanded ? 320 : 0
            height: 40
            radius: Theme.radius.md
            color: searchField.activeFocus ? Theme.fieldBgFocus : Theme.fieldBg
            clip: true
            visible: width > 1
            opacity: bar.searchExpanded ? 1 : 0

            Behavior on width { NumberAnimation { duration: Theme.dur.lg; easing.type: Theme.ease.standard } }
            Behavior on opacity { NumberAnimation { duration: Theme.dur.lg; easing.type: Theme.ease.standard } }
            Behavior on color { ColorAnimation { duration: Theme.dur.sm } }

            TextInput {
                id: searchField
                anchors.fill: parent
                anchors.leftMargin: 16
                anchors.rightMargin: 16
                verticalAlignment: TextInput.AlignVCenter
                color: Theme.text
                selectionColor: Theme.accentFill
                selectedTextColor: Theme.accentOn
                font.pixelSize: Theme.consoleType.caption.size
                font.weight: Theme.weight.medium
                clip: true
                selectByMouse: true

                onAccepted: bar.submitSearch()
                Keys.onEscapePressed: bar.toggleSearch()
            }

            Text {
                anchors.fill: searchField
                verticalAlignment: Text.AlignVCenter
                text: qsTr("Search")
                color: Theme.textMuted
                font: searchField.font
                visible: searchField.text.length === 0 && !searchField.activeFocus
            }
        }

        ConsoleIconButton {
            id: searchIcon
            icon: "search"
            active: bar.searchExpanded
            hints: [{ button: "south", label: qsTr("Search") }]
            onClicked: bar.searchClicked()
        }

        ConsoleIconButton {
            icon: "add"
            hints: [{ button: "south", label: qsTr("Add to library") }]
            onClicked: bar.addClicked()
        }

        Text {
            id: clock
            anchors.verticalCenter: parent.verticalCenter
            leftPadding: 8
            rightPadding: 8
            text: Qt.formatTime(_now, "HH:mm")
            color: Theme.text
            font.pixelSize: Theme.consoleType.subtitle.size
            font.weight: Theme.weight.medium

            property date _now: new Date()

            Timer {
                interval: 1000
                running: true
                repeat: true
                onTriggered: clock._now = new Date()
            }
        }

        ConsoleIconButton {
            hints: [{ button: "south", label: qsTr("Settings") }]
            onClicked: bar.appIconClicked()

            Image {
                id: face
                anchors.fill: parent
                anchors.margins: 3
                source: bar.avatar !== "" ? "file://" + bar.avatar : "qrc:/qt/qml/mitsuki/qml/icons/app.png"
                fillMode: Image.PreserveAspectCrop
                mipmap: true
                layer.enabled: true
                layer.textureSize: Theme.layerTextureSize(width, height, Screen.devicePixelRatio)
                layer.effect: RoundedRectMask {
                    radius: Theme.radius.md - face.anchors.margins
                }
            }
        }

        ConsoleIconButton {
            icon: "power_settings_new"
            iconColor: Theme.error
            hints: [{ button: "south", label: qsTr("Power") }]
            onClicked: bar.powerClicked()
        }
    }
}
