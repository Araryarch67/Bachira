import QtQuick
import QtQuick.Layouts
import QtQuick.Templates as T
import ".."
import "../parts"

Page {
    id: root
    title: "Picture"
    note: "Roblox draws larger than your screen, Bachira makes it finer and clearer. The game itself is not touched."
    readonly property var look: App.state.look
    property string example
    readonly property var size: App.state.screen
    function percent(s) { return Math.round(size[0] * s) + " x " + Math.round(size[1] * s) }
    Component.onCompleted: App.ask("example", [], u => root.example = u, () => {})

    // before and after
    Item {
        id: view
        Layout.fillWidth: true; implicitHeight: Math.min(380, width * 0.42); clip: true
        property real split: 0.5
        Rectangle { anchors.fill: parent; radius: 20; color: Theme.card }
        Image { id: img; source: root.example; anchors.fill: parent; fillMode: Image.PreserveAspectCrop; asynchronous: true; visible: false }
        ShaderEffectSource { id: src; sourceItem: img; hideSource: true; textureSize: Qt.size(view.width, view.height); smooth: true; visible: false; width: 1; height: 1 }
        ShaderEffect {
            anchors.fill: parent; visible: img.status === Image.Ready
            property var source: src
            property bool on: root.look.frame
            property real crisp: on ? a.now / 100 * 1.5 : 0
            property real clarity: on ? b.now / 100 * 0.9 : 0
            property real vivid: on ? c.now / 100 * 0.8 : 0
            property real curved: on ? d.now / 100 * 0.6 : 0
            property real split: view.split
            property real zoom: 1
            property size area: Qt.size(view.width, view.height)
            fragmentShader: dataDir + "/preview.frag.qsb"
        }
        Rectangle { x: view.width * view.split - 1; width: 2; height: parent.height; color: Theme.accent; Rectangle { anchors.centerIn: parent; width: 38; height: 38; radius: 19; color: Theme.accent; Icon { anchors.centerIn: parent; name: "swap"; color: Theme.onAccent } } }
        MouseArea { anchors.fill: parent; cursorShape: Qt.SplitHCursor; preventStealing: true; onPositionChanged: m => view.split = Math.max(0, Math.min(1, m.x / width)); onPressed: m => view.split = Math.max(0, Math.min(1, m.x / width)) }
        component Tag: Rectangle { property alias text: w.text; width: w.implicitWidth + 20; height: 26; radius: 13; color: "#b80b0a07"; anchors { bottom: parent.bottom; margins: 14 } Words { id: w; anchors.centerIn: parent; font.pixelSize: 12; strong: true; color: "#fbf6ea" } }
        Tag { text: "Before"; anchors.left: parent.left; opacity: view.split > 0.12 ? 1 : 0 }
        Tag { text: "Bachira"; anchors.right: parent.right; opacity: view.split < 0.88 ? 1 : 0 }
    }

    RowLayout {
        Layout.fillWidth: true; spacing: 12; uniformCellSizes: true
        Repeater {
            model: App.state.presets
            T.AbstractButton {
                id: p
                required property var modelData
                readonly property bool on: App.state.preset === modelData.id && root.look.frame
                Layout.fillWidth: true; implicitHeight: 84; hoverEnabled: true
                onClicked: App.set("preset", [modelData.id])
                HoverHandler { cursorShape: Qt.PointingHandCursor }
                background: Rectangle { radius: Theme.radius; color: p.on ? Theme.accent : p.hovered ? Theme.raised : Theme.card; border { width: p.visualFocus ? 2 : 0; color: Theme.text } Behavior on color { ColorAnimation { duration: Theme.quick } } }
                Column {
                    anchors { left: parent.left; right: parent.right; margins: 16; verticalCenter: parent.verticalCenter } spacing: 3
                    Words { text: p.modelData.name; strong: true; font.pixelSize: 16; color: p.on ? Theme.onAccent : Theme.text }
                    Words { width: parent.width; text: p.modelData.note; font.pixelSize: 12; wrapMode: Text.WordWrap; maximumLineCount: 2; color: p.on ? Qt.alpha(Theme.onAccent, 0.8) : Theme.dim }
                }
            }
        }
    }

    Panel {
        title: "Clearer picture"
        Line { name: "Use Bachira's frame"; note: "Off: Roblox opens as Sober alone would do it"; Toggle { checked: root.look.frame; onToggled: App.set("look", ["frame", checked]) } }
        Line {
            name: "Drawn at"; note: root.percent(root.look.scale) + (root.look.scale > 1 ? ", then made finer for your screen" : root.look.scale < 1 ? ", then enlarged. Faster" : ", as many pixels as your screen")
            Pick { options: App.state.scales.map(s => s + "x"); at: App.state.scales.indexOf(root.look.scale); onPicked: i => App.set("look", ["scale", App.state.scales[i]]) }
        }
        GridLayout {
            Layout.fillWidth: true; columns: 2; columnSpacing: 32; rowSpacing: 14; uniformCellWidths: true; opacity: root.look.frame ? 1 : 0.4; enabled: root.look.frame
            Slide { id: a; Layout.fillWidth: true; name: "Sharpness"; note: "Lines and textures"; value: root.look.sharp; onChosen: v => App.set("look", ["sharp", v]) }
            Slide { id: b; Layout.fillWidth: true; name: "Clarity"; note: "Shapes stand out"; value: root.look.clarity; onChosen: v => App.set("look", ["clarity", v]) }
            Slide { id: c; Layout.fillWidth: true; name: "Color"; note: "Pale colors wake up"; value: root.look.color; onChosen: v => App.set("look", ["color", v]) }
            Slide { id: d; Layout.fillWidth: true; name: "Depth"; note: "Darker darks"; value: root.look.depth; onChosen: v => App.set("look", ["depth", v]) }
        }
    }
    Panel {
        title: "What Roblox draws"; note: "These are the settings Roblox allows. Everything else about its picture is up to the game."
        enabled: App.state.managed; opacity: enabled ? 1 : 0.5
        Repeater {
            model: App.state.choices
            Line { id: l; required property var modelData; name: modelData.name; note: modelData.note; Pick { options: l.modelData.options; at: App.state.picked[l.modelData.id]; onPicked: i => App.set("choose", [l.modelData.id, i]) } }
        }
    }
    Words { text: "Changes count from the next start of Roblox"; color: Theme.dim; font.pixelSize: 13 }
}
