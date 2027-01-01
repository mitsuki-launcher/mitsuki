pragma ComponentBehavior: Bound

import QtQuick
import mitsuki 1.0
import "../lib/Framing.js" as Framing
import "../lib/Nav.js" as Nav

Item {
    id: root

    required property var app

    readonly property Item pageArea: pages
    readonly property var menuObstacles: [strip, playButton, configurePanel, appButtons, windowButtons]
    readonly property var actions: app.gameActionsRef
    readonly property bool inLibrary: app.currentView === "library"
    readonly property int edge: 20
    readonly property bool docked: app.appSettingsRef.showcaseLayout === "docked"

    function drawPool(tied) {
        return strip.matchedIds()
            .filter(id => !tied || !tied[id])
            .map(id => root.app.gameModelRef.index_of_id(id))
    }

    function releaseForLaunch() {
        pages.releaseForLaunch()
    }

    function _focusContent() {
        if (!trap.onTop || (storeTabs.visible && storeTabs.activeFocus)) return
        trap.reset()
        if (root.inLibrary) strip.focusList()
        else pages.forceActiveFocus()
    }

    function _openFocusedMenu() {
        const owner = Nav.navigableOwner(root.Window.activeFocusItem, root)
        return !!owner && typeof owner.navMenu === "function" && owner.navMenu() === true
    }

    Component.onCompleted: Qt.callLater(root._focusContent)

    Connections {
        target: root.app
        function onCurrentViewChanged() {
            topBar.searchText = ""
            topBar.defocusSearch()
            Qt.callLater(root._focusContent)
        }
    }

    Shortcut {
        sequence: StandardKey.Find
        enabled: OverlayStack.top === null && topBar.showSearch
        onActivated: topBar.focusSearch()
    }

    FocusTrap {
        id: trap
        host: null
        scope: root
        active: true
        sections: root.inLibrary ? [strip, playButton, configurePanel, news, appButtons, windowButtons] : [pageHeader, pages]
    }

    Keys.onPressed: (event) => {
        if (!trap.onTop) {
            event.accepted = false
            return
        }
        const step = Nav.tabCycleStep(event)
        event.accepted = true
        if (step !== 0 && storeTabs.visible) storeTabs.cycle(step)
        else if (event.key === Qt.Key_Escape && !root.inLibrary) root.app.showLibrary()
        else if (event.key === Qt.Key_E && root.inLibrary && root.actions.hasSelection) root.app.openGameSettings(root.actions.selectedIndex)
        else if (root.inLibrary && Nav.isVersionKey(event, root.Window.activeFocusItem)) event.accepted = strip.cycleVersion()
        else if (event.key === Qt.Key_F || event.key === Qt.Key_Menu) event.accepted = root._openFocusedMenu()
        else trap.handleKey(event)
    }

    ShowcaseArt {
        id: background
        anchors.fill: parent
        app: root.app
        custom: strip.currentBackground
        banner: strip.currentBanner
        frame: Framing.parse(strip.currentFrame)
        active: root.inLibrary
    }

    Loader {
        id: blurLoader
        active: root.app.appSettingsRef.showcaseFrostedPanels
        sourceComponent: ShowcaseBlur {
            background: background
            strength: root.app.appSettingsRef.showcaseFrostStrength
            quality: root.app.appSettingsRef.showcaseFrostQuality
        }
    }

    component AppButton: IconButton {
        id: appButton

        property string label: ""
        property bool badge: false

        size: 34
        radius: parent ? parent.buttonRadius : 0

        Item {
            anchors.centerIn: parent
            width: appButton.iconSize
            height: appButton.iconSize

            FlameBadge { shown: appButton.badge }
        }

        Tooltip {
            text: appButton.label
            tipVisible: appButton.hovered
            y: parent.height + gap
        }
    }

    component ButtonPanel: ShowcasePanel {
        id: buttonPanel

        default property alias buttons: buttonRow.data
        property alias spacing: buttonRow.spacing

        width: buttonRow.width + padding * 2
        height: buttonRow.height + padding * 2

        Row {
            id: buttonRow
            readonly property real buttonRadius: buttonPanel.buttonRadius
            spacing: Theme.space.xs
        }
    }

    component WindowButton: AppButton {
        size: 42
    }

    Item {
        anchors.fill: parent
        enabled: root.inLibrary

        EmptyState {
            anchors.fill: parent
            visible: root.app.gameModelRef.count === 0
            art: "qrc:/qt/qml/mitsuki/qml/icons/dino.png"
            artSize: Math.round(Math.min(root.width * 0.5, 480))
            textSize: Theme.type.display.size
            hintSize: Theme.type.subtitle.size
            text: qsTr("nothing here yet")
            hint: qsTr("open the store to install games, or add one yourself with the + button")
        }

        ShowcaseEmpty {
            anchors.fill: parent
            background: background
            shown: root.actions.hasSelection
        }

        ButtonPanel {
            id: appButtons
            backdrop: blurLoader.item
            x: root.docked
                ? (windowButtons.visible ? windowButtons.x - Theme.space.sm : parent.width - root.edge) - width
                : root.edge
            y: root.edge

            AppButton {
                icon: "add_bold"
                label: qsTr("Add")
                visible: root.app.appSettingsRef.showcaseAddOnTop
                onClicked: root.app.openAddMenu()
            }

            AppButton {
                icon: "storefront"
                label: qsTr("Store")
                visible: root.app.shownStores.length > 0
                onClicked: root.app.openFirstStore()
            }

            AppButton {
                icon: "download"
                label: qsTr("Downloads")
                badge: root.app.downloadModelRef.activeCount > 0
                onClicked: root.app.openDownloads()
            }

            AppButton {
                icon: "casino"
                label: qsTr("Draw a fortune")
                onClicked: root.app.openOmikujiDraw()
            }

            AppButton {
                icon: "sports_esports"
                label: qsTr("Console Mode")
                onClicked: root.app.appSettingsRef.applyShell("console")
            }

            AppButton {
                icon: "settings"
                label: qsTr("Settings")
                onClicked: root.app.openGlobalSettings()
            }
        }

        ButtonPanel {
            id: windowButtons
            backdrop: blurLoader.item
            x: parent.width - width - root.edge
            y: root.edge
            padding: Theme.space.xs
            spacing: 0
            visible: root.app.appSettingsRef.showcaseWindowButtons

            WindowButton {
                icon: "remove_bold"
                label: qsTr("Minimize")
                onClicked: root.app.showMinimized()
            }

            WindowButton {
                icon: "close_bold"
                label: qsTr("Close")
                onClicked: root.app.close()
            }
        }

        ShowcaseGameStrip {
            id: strip

            readonly property real topLimit: windowButtons.visible
                ? windowButtons.y + windowButtons.height + Theme.space.md : root.edge
            readonly property real bottomLimit: playButton.y - root.edge

            backdrop: blurLoader.item
            docked: root.docked
            alignment: root.app.appSettingsRef.showcaseAlignment
            showAdd: !root.app.appSettingsRef.showcaseAddOnTop
            x: docked ? 0 : parent.width - width - root.edge
            y: docked ? 0 : alignedY(height, topLimit, bottomLimit, playButton.y)
            availableHeight: docked ? parent.height : bottomLimit - topLimit
            gameModel: root.app.gameModelRef
            actions: root.actions
            appSettings: root.app.appSettingsRef
            menuObstacles: root.menuObstacles
            onAddClicked: root.app.openAddMenu()
            onMenuRequested: (index, x, y) => root.app.openGameMenu(index, x, y,
                strip.reorderActive ? () => strip.liftCurrent() : null)
        }

        ShowcasePlayButton {
            id: playButton
            anchors.right: parent.right
            anchors.bottom: parent.bottom
            anchors.margins: root.edge
            anchors.bottomMargin: root.edge + Theme.space.md
            visible: root.actions.hasSelection
            actions: root.actions
            onMenuRequested: (index, x, y) => root.app.openGameMenu(index, x, y, null)
            onActivityClicked: root.app.openDownloads()
        }

        ButtonPanel {
            id: configurePanel
            backdrop: blurLoader.item
            x: playButton.x - width - Theme.space.md
            y: playButton.y + Math.round((playButton.height - height) / 2)
            padding: Theme.space.xs
            visible: playButton.visible

            IconButton {
                icon: "settings"
                size: 38
                radius: configurePanel.buttonRadius
                tooltip: qsTr("Configure")
                onClicked: root.app.openGameSettings(root.actions.selectedIndex)
            }
        }

        ShowcaseNews {
            id: news
            backdrop: blurLoader.item
            x: root.edge + (root.docked ? strip.width : 0)
            anchors.bottom: parent.bottom
            anchors.bottomMargin: root.edge
            fadeDuration: background.fadeDuration
            zoom: root.app.appSettingsRef.showcaseNewsZoom
            availableWidth: configurePanel.x - root.edge - x
            availableHeight: parent.height - appButtons.y - appButtons.height - root.edge * 2
            banners: root.app.appSettingsRef.showcaseNews ? background.banners : []
            tabs: root.app.appSettingsRef.showcaseNews ? background.tabs : []
        }
    }

    FadePanel {
        shown: !root.inLibrary
        radius: 0

        MouseArea { anchors.fill: parent }

        Rectangle {
            id: pageHeader
            anchors.left: parent.left
            anchors.right: parent.right
            height: topBar.height
            color: Theme.navBg

            IconButton {
                id: backButton
                anchors.left: parent.left
                anchors.leftMargin: Theme.space.md
                anchors.verticalCenter: parent.verticalCenter
                icon: "arrow_back"
                size: 34
                radius: Theme.radius.md
                onClicked: root.app.showLibrary()
            }

            SegmentedControl {
                id: storeTabs

                readonly property int minSearchSpace: 180

                anchors.left: backButton.right
                anchors.leftMargin: Theme.space.sm
                anchors.verticalCenter: parent.verticalCenter
                width: visible ? Math.min(options.length * 104, parent.width - x - minSearchSpace) : 0
                height: 36
                visible: currentIndex >= 0
                options: root.app.shownStores
                currentIndex: options.findIndex(s => s.name.toLowerCase() === root.app.currentView)
                onSelected: (index) => root.app.openStore(options[index].name)

                function cycle(step) {
                    selected((currentIndex + step + options.length) % options.length)
                }
            }

            TopBar {
                id: topBar
                anchors.left: storeTabs.right
                anchors.right: parent.right
                currentTabLabel: qsTr("Downloads")
                showTitle: !storeTabs.visible
                showSearch: storeTabs.visible
                searchOnRight: true
                showAddButton: false
                showConsoleButton: false
                onSearchDismissed: {
                    defocusSearch()
                    root._focusContent()
                }
            }
        }

        AppPages {
            id: pages
            anchors.top: pageHeader.bottom
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.bottom: parent.bottom
            app: root.app
            bannerCards: true
            searchText: topBar.searchText
        }
    }
}
