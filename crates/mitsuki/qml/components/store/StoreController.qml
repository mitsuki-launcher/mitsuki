import QtQuick

Item {
    id: ctrl

    anchors.fill: parent
    z: 900

    required property var storeModel
    required property Component installDialog
    property var gameModel: null
    property var downloadModel: null
    property var defaults: null
    property int runnersVersion: 0

    property var activeDownloads: ({})
    readonly property bool repairable: true
    property var _dialog: null

    signal installEnqueued()

    function syncDownloads() {
        if (!ctrl.downloadModel) {
            ctrl.activeDownloads = ({})
            return
        }
        try { ctrl.activeDownloads = JSON.parse(ctrl.downloadModel.source_state_json(ctrl.storeModel.store)) || ({}) }
        catch (e) { ctrl.activeDownloads = ({}) }
    }

    Component.onCompleted: {
        ctrl._dialog = ctrl.installDialog.createObject(ctrl, {
            storeModel: ctrl.storeModel,
            gameModel: Qt.binding(() => ctrl.gameModel),
            defaults: Qt.binding(() => ctrl.defaults),
            runnersVersion: Qt.binding(() => ctrl.runnersVersion)
        })
        ctrl.syncDownloads()
    }
    onDownloadModelChanged: syncDownloads()

    function activate(index) {
        ctrl._dialog.gameIndex = index
        ctrl._dialog.show()
    }

    function refresh() {
        ctrl.storeModel.refresh_tools()
        if (ctrl.storeModel.isLoggedIn) ctrl.storeModel.refresh()
    }

    Connections {
        target: ctrl._dialog
        function onCancelled() { ctrl._dialog.hide() }
        function onInstallEnqueued(id) {
            ctrl._dialog.hide()
            ctrl.installEnqueued()
        }
    }

    Connections {
        target: ctrl.downloadModel
        function onState_changed() { ctrl.syncDownloads() }
        function onInstall_created(id, source, appId, displayName, installPath, prefixPath, runnerVersion, dlcs) {
            if (source !== ctrl.storeModel.store || !ctrl.gameModel) return
            let newId = ctrl.gameModel.store_import_after_install(source, appId, displayName, prefixPath, runnerVersion, dlcs)
            if (newId) ctrl.storeModel.refresh()
        }
    }
}
