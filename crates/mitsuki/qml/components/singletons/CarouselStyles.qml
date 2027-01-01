pragma Singleton

import QtQuick

QtObject {
    function options() {
        return [
            { label: qsTr("Banner"), value: "banner" },
            { label: qsTr("Tiles"), value: "tiles" }
        ]
    }
}
