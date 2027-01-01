pragma ComponentBehavior: Bound

import QtQuick
import mitsuki 1.0
import QtQuick.Layouts
import "../../lib/RunnerGrouping.js" as RG
import "../../lib/ArchiveAssets.js" as AA
import "../../lib/Format.js" as Format
import "../../lib/Paths.js" as Paths

DialogCard {
    sizeKey: "gacha_install"
    id: root

    property var gameModel: null
    property var downloadModel: null
    property var archiveManager: null

    property var advised: null
    property int assetIndex: 0
    property bool runnerInstalling: false
    property string runnerPhase: ""
    property real runnerPercent: 0
    property string runnerError: ""

    readonly property bool hasAdvised: advised !== null && advised !== undefined
    readonly property bool advisedLatest: hasAdvised && advised.latest === true
    readonly property var advisedAssets: hasAdvised && !advisedLatest ? advised.assets : []
    readonly property var advisedStems: AA.stems(advisedAssets)
    readonly property var advisedLabels: AA.labels(advisedAssets)
    readonly property string chosenStem: advisedStems[assetIndex] || ""
    readonly property string advisedSteamDir:
        hasAdvised && chosenStem !== "" && advised.steamProtonDirs
            ? (advised.steamProtonDirs[chosenStem] || "") : ""
    readonly property bool advisedInstalled: advisedLatest
        ? advised.installed === true
        : hasAdvised && chosenStem !== ""
            && (advised.installedDirs.indexOf(chosenStem) >= 0 || advisedSteamDir !== "")
    readonly property bool advisedSelected:
        hasAdvised && runnerOptions.length > 0
        && runnerOptions[runnerIndex] && runnerOptions[runnerIndex].isAdvisedEntry === true
    readonly property color advisedTint: advisedInstalled ? Theme.success : Theme.warning

    property int runnersVersion: 0
    onRunnersVersionChanged: if (root.shown) loadRunners()

    property string manifestId: ""
    property var manifest: null

    readonly property var editionOptions:
        selectedEdition && selectedEdition.options ? selectedEdition.options.filter(o => !o.required) : []
    readonly property var optionRows: editionOptions.filter(o => o.at_install)
    property var toggledOptions: ({})

    function optionEnabled(option) {
        return root.toggledOptions[option.id] ?? option.default
    }

    function optionsCsv() {
        return root.editionOptions.filter(root.optionEnabled).map(o => o.id).join(",")
    }

    signal installEnqueued(string downloadId)
    signal imported(string gameId)
    signal cancelled()

    property int editionIndex: 0
    property string installPath: ""
    property string prefixPath: ""
    property string tempPath: ""
    property var defaults: null
    property var runnerOptions: []
    property int runnerIndex: 0

    property var packGroups: []
    property var packPicks: []

    property real installFreeBytes: -1
    property real tempFreeBytes: -1
    property real downloadBytes: -1
    property real installBytes: -1
    property string sizeError: ""
    property string _sizeRequestId: ""

    property real existingTempBytes: 0
    property int existingTempSegments: 0
    property bool existingInstall: false
    property string existingVersion: ""
    property var installedPacks: []
    property string importDir: ""
    readonly property string detectedEdition:
        gameModel && importDir !== "" ? gameModel.gacha_detect_edition(manifestId, importDir) : ""
    readonly property bool editionMatches: detectedEdition === editionId
    readonly property bool directImport: existingInstall && importDir !== "" && importDir === (installPath || "").trim()

    readonly property string displayName: root.manifest ? root.manifest.display_name : ""
    readonly property string installFolderName:
        gameModel && editionId !== "" ? Paths.folderName(gameModel.gacha_folder_name(manifestId, editionId)) : ""
    readonly property var editions:
        root.manifest && root.manifest.editions ? root.manifest.editions : []
    readonly property string packsContext: editionId + "|" + existingInstall + "|" + installedPacks.join(",")
    readonly property var selectedEdition:
        editions.length ? editions[Math.max(0, Math.min(editionIndex, editions.length - 1))] : null
    readonly property string editionId: selectedEdition ? (selectedEdition.id || "") : ""
    readonly property bool usesTempDir: selectedEdition ? selectedEdition.uses_temp_dir : true
    readonly property string runnerLink: selectedEdition ? (selectedEdition.runner || "") : ""
    readonly property string appIdPrefix:
        root.manifest ? (root.manifest.app_id_prefix || "") : ""
    readonly property string appId: {
        if (appIdPrefix === "" || editionId === "") return ""
        return appIdPrefix + ":" + editionId
    }

    property bool mergeEditions: true
    readonly property string otherEdition: appId !== "" ? gameModel.gachaOtherEdition(appId) : ""
    readonly property string mergeWith: mergeEditions ? otherEdition : ""

    readonly property string effectiveInstallPath: installFolderName === ""
        ? ""
        : Paths.join(installPath, installFolderName)

    maxWidth: 920

    function effectiveTempPath() {
        return tempPath.trim() !== "" ? tempPath.trim() : installPath.trim()
    }

    function existingInstallNote() {
        if (!existingInstall) return ""
        return existingVersion !== ""
            ? qsTr("Existing install detected · v%1").arg(existingVersion)
            : qsTr("Unknown version")
    }

    function tempNote() {
        if (existingTempSegments > 0) {
            return qsTr("Found existing files · %1").arg(Format.formatBytesShort(existingTempBytes))
        }
        return downloadBytes > 0 && !existingInstall ? qsTr("%1 download").arg(Format.formatBytesShort(downloadBytes)) : ""
    }

    function packsToDownload() {
        return packPicks.filter(id => !installedPacks.includes(id))
    }

    function defaultPacks() {
        return [].concat(...packGroups.map(groupDefaults))
    }

    function groupDefaults(group) {
        if (!existingInstall) return group.defaults
        if (!group.single) return []
        const installed = group.packs.map(p => p.id).filter(id => installedPacks.includes(id))
        if (installed.length === 0) return group.exclusive ? group.defaults : []
        const preferred = group.defaults.filter(id => installed.includes(id))
        return preferred.length > 0 ? preferred : installed.slice(0, 1)
    }

    function pickOnly(group, id) {
        packPicks = packPicks.filter(p => !group.packs.some(other => other.id === p)).concat([id])
    }

    function loadPackPicker() {
        try { packGroups = JSON.parse(gameModel.gacha_pack_picker(manifestId, editionId) || "[]") }
        catch (e) { packGroups = [] }
        packPicks = defaultPacks()
    }

    function togglePack(id) {
        packPicks = packPicks.includes(id) ? packPicks.filter(p => p !== id) : packPicks.concat([id])
    }

    function hasEnoughSpace() {
        if (existingInstall) return true
        if (installFreeBytes < 0) return false
        if (downloadBytes < 0 || installBytes < 0) return false
        if (!usesTempDir) return installFreeBytes >= installBytes
        if (tempFreeBytes < 0) return false
        let tempNeeded = Math.max(0, downloadBytes - existingTempBytes)
        if (tempFreeBytes < tempNeeded) return false
        return existingTempSegments > 0 || installFreeBytes >= installBytes
    }

    onInstallPathChanged: { refreshFreeSpace(); selectOwner(); refreshExisting() }
    onEffectiveInstallPathChanged: refreshExisting()
    onTempPathChanged: { refreshFreeSpace(); refreshExisting() }
    onEditionIdChanged: {
        if (root.manifest) loadPackPicker()
        if (root.shown) sizeFetchDebounce.restart()
    }
    onRunnerLinkChanged: if (root.shown) { loadAdvised(); loadRunners() }
    onPackPicksChanged: if (root.shown) sizeFetchDebounce.restart()
    onPacksContextChanged: packPicks = defaultPacks()

    Timer {
        id: sizeFetchDebounce
        interval: 200
        repeat: false
        onTriggered: root.refreshInstallSize()
    }

    Connections {
        target: root.gameModel
        function onInstall_size_result(requestId, payload) {
            if (requestId !== root._sizeRequestId) return
            root._sizeRequestId = ""
            let p = {}
            try { p = JSON.parse(payload) || {} } catch (e) { p = {} }
            if (p.error && p.error.length > 0) {
                root.sizeError = p.error
                root.downloadBytes = -1
                root.installBytes = -1
            } else {
                root.sizeError = ""
                root.downloadBytes = parseInt(p.download) || 0
                root.installBytes = parseInt(p.install) || 0
            }
        }
    }

    function resetState() {
        manifest = null
        editionIndex = 0
        installPath = ""
        prefixPath = ""
        tempPath = ""
        runnerOptions = []
        runnerIndex = 0
        packGroups = []
        packPicks = []
        installFreeBytes = -1
        tempFreeBytes = -1
        downloadBytes = -1
        installBytes = -1
        sizeError = ""
        _sizeRequestId = ""
        clearExisting()
        advised = null
        assetIndex = 0
        runnerInstalling = false
        runnerPhase = ""
        runnerPercent = 0
        runnerError = ""
        toggledOptions = ({})
        mergeEditions = true
        sizeFetchDebounce.stop()
    }

    function show() {
        if (!gameModel || manifestId === "") return
        let raw = gameModel.get_gacha_manifest(manifestId)
        if (!raw || raw.length === 0) {
            console.warn("[GachaInstallDialog] unknown manifest:", manifestId)
            return
        }
        let m = null
        try { m = JSON.parse(raw) } catch (e) { m = null }
        if (!m) {
            console.warn("[GachaInstallDialog] failed to parse manifest:", manifestId)
            return
        }

        resetState()
        manifest = m

        loadPackPicker()

        installPath = defaults ? defaults.installDir() : ""
        if (defaults) prefixPath = defaults.getConfig()["wine.prefix"] || ""
        loadRunners()
        loadAdvised()
        refreshFreeSpace()
        refreshInstallSize()
        refreshExisting()
        open()
        forceActiveFocus()
    }

    function hide() { close() }

    onCloseRequested: { root.cancelled(); root.close() }

    function loadRunners() {
        if (!gameModel) return
        let opts = RG.groupRunnersOrSystem(gameModel.list_runners())

        if (hasAdvised) {
            opts = [{
                label: advised.tag,
                value: "__advised__",
                isAdvisedEntry: true,
                tint: advisedTint
            }].concat(opts)
            runnerOptions = opts
            runnerIndex = 0
            return
        }

        runnerOptions = opts
        let def = defaults ? (defaults.getConfig()["wine.version"] || "") : ""
        runnerIndex = RG.selectedIndex(opts, def)
    }

    function loadAdvised() {
        advised = null
        assetIndex = 0
        runnerError = ""
        runnerInstalling = false
        if (!archiveManager || runnerLink === "") return
        archiveManager.fetchAdvisedRunner(runnerLink)
    }

    function selectedRunner() {
        if (advisedSelected && advisedLatest) return advised.tag
        if (advisedSelected && chosenStem !== "") {
            if (advised.installedDirs.indexOf(chosenStem) >= 0) return chosenStem
            return advisedSteamDir !== "" ? "steam:" + advisedSteamDir : chosenStem
        }
        return runnerOptions.length > 0 ? runnerOptions[runnerIndex].value : "system"
    }

    function startInstall() {
        if (advisedSelected && !advisedInstalled && !advisedLatest) {
            runnerError = ""
            runnerPhase = ""
            runnerPercent = 0
            runnerInstalling = true
            archiveManager.installAdvisedRunner(
                runnerLink, advisedAssets[assetIndex].name
            )
            return
        }
        commitInstall()
    }

    function commitInstall() {
        let runner = selectedRunner()
        let importing = existingInstall
        if (importing && !downloadModel.gacha_supports_import(manifestId, editionId)) {
            let gid = gameModel.gacha_import_after_install(
                manifestId, editionId, importDir, runner, prefixPath,
                optionsCsv(), packPicks.join(","), mergeWith
            )
            if (gid) packsToDownload().forEach(pack => gameModel.add_gacha_pack(gid, pack))
            imported(gid || "")
            close()
            return
        }
        let id = downloadModel.enqueue_gacha(
            manifestId, editionId, packsToDownload().join(","),
            importing ? importDir : effectiveInstallPath,
            runner, prefixPath, tempPath, importing, optionsCsv(), mergeWith
        )
        if (id && id.length > 0) installEnqueued(id)
        close()
    }

    Connections {
        target: root.archiveManager

        function onAdvisedRunnerReady(link, json, error) {
            if (link !== root.runnerLink) return
            if (error && error.length > 0) {
                root.advised = null
                root.runnerError = error
                return
            }
            try { root.advised = JSON.parse(json) } catch (e) { root.advised = null }
            root.assetIndex = 0
            root.loadRunners()
        }
    }

    Connections {
        target: root.archiveManager
        enabled: root.runnerInstalling

        function onInstallProgress(category, source, tag, phase, percent) {
            if (!root.hasAdvised || tag !== root.advised.tag) return
            root.runnerPhase = phase
            root.runnerPercent = percent
        }
        function onInstallCompleted(category, source, tag, dir) {
            if (!root.hasAdvised || tag !== root.advised.tag) return
            root.runnerInstalling = false
            root.commitInstall()
        }
        function onInstallFailed(category, source, tag, error) {
            if (!root.hasAdvised || tag !== root.advised.tag) return
            root.runnerInstalling = false
            root.runnerError = error
        }
    }

    function refreshFreeSpace() {
        if (!gameModel || installPath.trim() === "") {
            installFreeBytes = -1; tempFreeBytes = -1; return
        }
        installFreeBytes = Paths.freeBytes(gameModel, installPath.trim())

        let tp = effectiveTempPath()
        tempFreeBytes = tp === installPath.trim() ? installFreeBytes : Paths.freeBytes(gameModel, tp)
    }

    function refreshInstallSize() {
        if (!gameModel || !manifest) {
            downloadBytes = -1; installBytes = -1; sizeError = ""; return
        }
        downloadBytes = -2
        installBytes = -2
        sizeError = ""
        let id = "gacha-" + Date.now().toString(36) + "-" + Math.random().toString(36).substring(2, 8)
        _sizeRequestId = id
        gameModel.fetch_gacha_install_size(id, manifestId, editionId, packsToDownload().join(","))
    }

    function selectOwner() {
        const path = installPath.trim()
        if (!gameModel || !manifest || path === "") return
        const owner = gameModel.gacha_detect_edition(manifestId, path)
        const index = editions.findIndex(e => e.id === owner)
        if (index >= 0) editionIndex = index
    }

    function editionTone(index) {
        if (detectedEdition === "") return null
        if (editions[index].id === detectedEdition) return Theme.success
        return index === editionIndex ? Theme.warning : null
    }

    function _inspect(path, temp) {
        let out = {}
        try { out = JSON.parse(gameModel.gacha_check_existing_install(manifestId, editionId, path, temp) || "{}") || {} }
        catch (e) { out = {} }
        return out
    }

    function clearExisting() {
        existingTempBytes = 0
        existingTempSegments = 0
        existingInstall = false
        existingVersion = ""
        importDir = ""
        installedPacks = []
    }

    function refreshExisting() {
        if (!gameModel || !manifest) { clearExisting(); return }
        let rawPath = (installPath || "").trim()
        if (rawPath !== "") {
            let direct = _inspect(rawPath, "")
            if (direct.has_install === true) {
                existingTempBytes = 0; existingTempSegments = 0
                existingInstall = true
                existingVersion = (typeof direct.installed_version === "string") ? direct.installed_version : ""
                importDir = rawPath
                installedPacks = direct.installed_packs || []
                return
            }
        }
        if (effectiveInstallPath === "") { clearExisting(); return }
        let nested = _inspect(effectiveInstallPath, tempPath.trim())
        existingTempBytes = parseInt(nested.bytes) || 0
        existingTempSegments = parseInt(nested.segments) || 0
        existingInstall = nested.has_install === true
        existingVersion = (typeof nested.installed_version === "string") ? nested.installed_version : ""
        importDir = existingInstall ? effectiveInstallPath : ""
        installedPacks = existingInstall ? (nested.installed_packs || []) : []
    }

    component Cell: ColumnLayout {
        Layout.fillWidth: true
        Layout.alignment: Qt.AlignTop
        spacing: Theme.space.sm
    }

    component LabeledCell: Cell {
        id: labeledCell

        property string label: ""
        default property alias content: slot.data

        spacing: Theme.space.xs

        FieldLabel { text: labeledCell.label }

        ColumnLayout {
            id: slot
            Layout.fillWidth: true
            spacing: Theme.space.sm
        }
    }

    body: GridLayout {
        width: parent.width
        columns: width >= Theme.scaled(700) ? 2 : 1
        uniformCellWidths: true
        columnSpacing: Theme.space.xl
        rowSpacing: Theme.space.xl

        RowLayout {
            Layout.fillWidth: true
            Layout.columnSpan: parent.columns
            spacing: Theme.space.md

            SvgIcon {
                name: "local_activity"
                size: 20
                color: Theme.textMuted
                Layout.alignment: Qt.AlignVCenter
            }

            Text {
                Layout.fillWidth: true
                text: root.displayName ? qsTr("Install %1").arg(root.displayName) : qsTr("Install")
                color: Theme.text
                font.pixelSize: Theme.type.headline.size
                font.weight: Theme.weight.demiBold
                elide: Text.ElideRight
            }
        }

        LabeledCell {
            label: qsTr("Edition")
            visible: root.editions.length > 1

            SegmentedControl {
                Layout.fillWidth: true
                options: root.editions
                currentIndex: root.editionIndex
                toneOf: root.editionTone
                onSelected: (index) => root.editionIndex = index
            }

            SwitchField {
                id: mergeSwitch
                Layout.fillWidth: true
                visible: root.otherEdition !== ""
                label: qsTr("Merge with the edition in your library")
                description: qsTr("Both share one card. Versions in its menu picks which one it shows.")
                checked: root.mergeEditions
                onToggled: (val) => root.mergeEditions = val
            }
        }

        SpotlightTarget { key: "install.merge"; target: mergeSwitch }

        Cell {
            M3FileField {
                Layout.fillWidth: true
                label: qsTr("Installation path")
                placeholder: root.defaults ? root.defaults.installDir() : ""
                selectFolder: true
                gameModel: root.gameModel
                text: root.installPath
                trailingHint: root.directImport || !root.installFolderName ? "" : "/" + root.installFolderName
                onTextEdited: (t) => root.installPath = t
                onAccepted: (p) => root.installPath = p
            }

            DiskSpaceCard {
                Layout.fillWidth: true
                gameModel: root.gameModel
                path: root.installPath
                freeBytes: root.installFreeBytes
                installBytes: root.existingInstall ? -1 : root.installBytes
                calculating: root.downloadBytes === -2
                unavailable: root.sizeError !== ""
                note: root.existingInstallNote()
                noteColor: Theme.accent
            }

            TmpfsNote {
                Layout.fillWidth: true
                gameModel: root.gameModel
                path: root.installPath
            }

            NoteChip {
                Layout.fillWidth: true
                visible: root.existingInstall && root.editions.length > 1
                icon: root.editionMatches ? "info" : "warning"
                tone: root.editionMatches ? Theme.success : Theme.warning
                text: {
                    if (root.detectedEdition === "") {
                        return qsTr("Select the region this folder holds. Importing the wrong one will not match these files.")
                    }
                    const text = root.editionMatches
                        ? qsTr("This folder holds the %1 version, and it has been selected for you, baby.")
                        : qsTr("This folder holds the %1 version.")
                    return text.arg(root.editions.find(e => e.id === root.detectedEdition).label)
                }
            }
        }

        Repeater {
            model: root.packGroups

            LabeledCell {
                id: packCell
                required property var modelData

                label: PackLabels.section(modelData.kind)

                SegmentedControl {
                    Layout.fillWidth: true
                    visible: packCell.modelData.single
                    options: packCell.modelData.packs
                    currentIndex: Math.max(0, options.findIndex(p => root.packPicks.includes(p.id)))
                    onSelected: (index) => root.pickOnly(packCell.modelData, options[index].id)
                }

                FieldSurface {
                    Layout.fillWidth: true
                    visible: !packCell.modelData.single
                    implicitHeight: packGrid.implicitHeight + packGrid.anchors.margins * 2

                    GridLayout {
                        id: packGrid
                        anchors.left: parent.left
                        anchors.right: parent.right
                        anchors.top: parent.top
                        anchors.margins: Theme.space.xs
                        columns: 2
                        uniformCellWidths: true
                        columnSpacing: Theme.space.xs
                        rowSpacing: Theme.space.xs

                        Repeater {
                            model: packCell.modelData.single ? [] : packCell.modelData.packs

                            CheckRow {
                                id: packRow
                                required property var modelData
                                readonly property bool onDisk: root.installedPacks.includes(modelData.id)

                                Layout.fillWidth: true
                                enabled: !onDisk
                                opacity: onDisk ? 0.55 : 1
                                checked: onDisk || root.packPicks.includes(modelData.id)
                                text: modelData.label
                                onToggled: root.togglePack(modelData.id)
                            }
                        }
                    }
                }
            }
        }

        Cell {
            visible: root.usesTempDir

            M3FileField {
                Layout.fillWidth: true
                label: qsTr("Temp path (optional)")
                placeholder: qsTr("next to install path (auto)")
                selectFolder: true
                gameModel: root.gameModel
                text: root.tempPath
                onTextEdited: (t) => root.tempPath = t
                onAccepted: (p) => root.tempPath = p
            }

            DiskSpaceCard {
                Layout.fillWidth: true
                gameModel: root.gameModel
                path: root.effectiveTempPath()
                freeBytes: root.tempFreeBytes
                neededBytes: root.existingInstall ? 0 : Math.max(0, root.downloadBytes - root.existingTempBytes)
                note: root.tempNote()
                noteColor: root.existingTempSegments > 0 ? Theme.accent : Theme.text
                downloadBytes: root.existingTempSegments > 0 ? root.downloadBytes : -1
            }
        }

        Cell {
            M3Dropdown {
                Layout.fillWidth: true
                label: qsTr("Runner")
                enabled: !root.runnerInstalling
                options: root.runnerOptions
                currentIndex: root.runnerIndex
                onSelected: (v) => {
                    for (let i = 0; i < root.runnerOptions.length; i++) {
                        if (root.runnerOptions[i].value === v) { root.runnerIndex = i; break }
                    }
                }
            }

            Text {
                Layout.fillWidth: true
                visible: root.advisedSelected
                text: root.advisedInstalled
                    ? qsTr("This runner is advised to play this game, and is installed.")
                    : root.advisedLatest
                        ? qsTr("This runner is advised to play this game. It downloads on first launch.")
                        : qsTr("This runner is advised to play this game.")
                color: root.advisedTint
                font.pixelSize: Theme.type.label.size
                wrapMode: Text.WordWrap
            }

            M3Dropdown {
                Layout.fillWidth: true
                visible: root.advisedSelected && root.advisedAssets.length > 1
                label: qsTr("Release file")
                enabled: !root.runnerInstalling
                options: root.advisedLabels.map((l, i) => ({ label: l, value: i }))
                currentIndex: root.assetIndex
                onSelected: (v) => root.assetIndex = v
            }

            ColumnLayout {
                Layout.fillWidth: true
                visible: root.runnerInstalling || root.runnerError !== ""
                spacing: Theme.space.xs

                Text {
                    Layout.fillWidth: true
                    text: root.runnerError !== ""
                        ? root.runnerError
                        : qsTr("Installing the runner... %1").arg(root.runnerPhase)
                    color: root.runnerError !== "" ? Theme.error : Theme.textMuted
                    font.pixelSize: Theme.type.caption.size
                    wrapMode: Text.WordWrap
                }

                LinearProgress {
                    Layout.fillWidth: true
                    visible: root.runnerInstalling
                    value: root.runnerPercent / 100
                    trackColor: Theme.alpha(Theme.text, 0.16)
                }
            }
        }

        Cell {
            M3FileField {
                Layout.fillWidth: true
                label: qsTr("Prefix path (optional)")
                placeholder: qsTr("created per game (auto)")
                selectFolder: true
                gameModel: root.gameModel
                text: root.prefixPath
                onTextEdited: (t) => root.prefixPath = t
                onAccepted: (p) => root.prefixPath = p
            }
        }

        LabeledCell {
            label: qsTr("Misc")
            visible: root.optionRows.length > 0

            Repeater {
                model: root.optionRows

                SwitchField {
                    required property var modelData
                    Layout.fillWidth: true
                    label: modelData.label
                    description: modelData.description !== ""
                        ? modelData.description
                        : (modelData.companion && modelData.companion.repo
                            ? modelData.companion.repo.replace(/^https?:\/\//, "")
                            : "")
                    checked: root.optionEnabled(modelData)
                    onToggled: (val) => {
                        let next = Object.assign({}, root.toggledOptions)
                        next[modelData.id] = val
                        root.toggledOptions = next
                    }
                }
            }
        }
    }

    actions: Row {
        spacing: Theme.space.sm

        M3Button {
            text: qsTr("Cancel")
            variant: "text"
            onClicked: { root.cancelled(); root.close() }
        }
        M3Button {
            text: root.existingInstall
                ? qsTr("Import")
                : (root.existingTempSegments > 0 ? qsTr("Resume") : qsTr("Install"))
            variant: "filled"
            enabled: root.manifest !== null
                && root.installPath.trim().length > 0
                && root.hasEnoughSpace()
                && !root.runnerInstalling
            onClicked: root.startInstall()
        }
    }
}
