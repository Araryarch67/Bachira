import QtQuick
import QtQuick.Effects
import ".."

// A picture from Roblox with round corners; a hexagon while there is none
Item {
    id: root
    property url source
    property real radius: 14
    readonly property bool there: img.status === Image.Ready
    Rectangle { anchors.fill: parent; radius: root.radius; color: Theme.raised; Image { anchors.centerIn: parent; width: 40; height: 40; sourceSize: Qt.size(80, 80); source: dataDir + "/bachira.svg"; opacity: 0.25; visible: !root.there } }
    Image { id: img; anchors.fill: parent; source: root.source; fillMode: Image.PreserveAspectCrop; asynchronous: true; smooth: true; mipmap: true; visible: GraphicsInfo.api === GraphicsInfo.Software }
    Rectangle { id: shape; anchors.fill: parent; radius: root.radius; visible: false; layer.enabled: true }
    MultiEffect { anchors.fill: parent; source: img; maskEnabled: true; maskSource: shape; maskThresholdMin: 0.5; maskSpreadAtMin: 1; opacity: root.there ? 1 : 0; Behavior on opacity { NumberAnimation { duration: 250 } } }
}
