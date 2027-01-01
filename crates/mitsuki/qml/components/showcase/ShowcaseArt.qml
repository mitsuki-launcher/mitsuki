import QtQuick
import mitsuki 1.0
import "../lib/Artwork.js" as Artwork

ShowcaseBackground {
    id: root

    required property var app
    property string custom: ""
    property string banner: ""
    property bool active: true
    property bool publisherVideo: true
    property alias gameId: feed.gameId

    readonly property bool customVideo: Artwork.isVideo(custom)
    readonly property var banners: feed.banners
    readonly property var tabs: feed.tabs

    choices: [
        { file: custom, moving: customVideo || Artwork.isAnimation(custom) },
        { file: customVideo ? "" : custom, moving: false },
        { file: feed.video, moving: true },
        { file: feed.background, moving: false },
        { file: banner, moving: false }
    ]
    settled: feed.upToDate
    playing: active && (Window.active || !app.gameActionsRef.anyRunning)
    onMovingUnloaded: app.trimHeapSoon()

    ShowcaseFeed {
        id: feed
        gameModel: root.app.gameModelRef
        gameId: root.app.gameActionsRef.selectedGameId
        language: root.app.appSettingsRef.language
        animated: root.publisherVideo && !Theme.reducedMotion && root.custom === ""
    }
}
