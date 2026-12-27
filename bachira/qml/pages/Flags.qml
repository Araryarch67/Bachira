import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import ".."
import "../parts"

Page {
    id: root
    title: "Flags"
    note: "Switches inside of Roblox. It listens to " + App.state.allowed.length + " of them and ignores all others, so only those can be added."
    property string look
    readonly property var shown: App.state.flags.filter(f => (presets.checked || !f.preset) && f.name.toLowerCase().includes(look.toLowerCase()))

    Panel {
        Line { name: "Use flags"; note: "Off: Roblox gets none of them. They are kept here"; Toggle { checked: App.state.managed; onToggled: App.set("manage", [checked]) } }
        Line { name: "List those of the choices below too"; Toggle { id: presets; checked: true } }
    }
    Panel {
        title: "What Roblox draws"; note: "The higher, the clearer and the more work for the graphics card"
        enabled: App.state.managed; opacity: enabled ? 1 : 0.5
        Line { name: "All at once"; Pick { options: App.state.sets.map(s => s.name); at: App.state.sets.findIndex(s => s.id === App.state.set); onPicked: i => App.set("together", [App.state.sets[i].id]) } }
        Repeater {
            model: App.state.choices
            Line { id: l; required property var modelData; name: modelData.name; note: modelData.note; Pick { options: l.modelData.options; at: App.state.picked[l.modelData.id]; onPicked: i => App.set("choose", [l.modelData.id, i]) } }
        }
    }
    RowLayout {
        Layout.fillWidth: true; spacing: 8
        Field { Layout.fillWidth: true; placeholderText: "Search flags"; onTextChanged: root.look = text }
        Push { text: "Add"; sign: "add"; main: true; onClicked: add.open() }
        Push { text: "Paste JSON"; onClicked: { json.text = ""; many.open() } }
        Push { text: "Copy JSON"; onClicked: App.ask("flag_text", [], t => App.copy(t)) }
        Push { text: "Reset"; quiet: true; onClicked: confirm.ask("Remove all flags?", "The choices above go too. Roblox then decides everything itself.", "Remove", () => App.set("flag_reset", [])) }
    }
    Column {
        Layout.fillWidth: true; spacing: 6
        Repeater {
            model: root.shown
            Rectangle {
                id: f
                required property var modelData
                width: parent.width; height: 54; radius: 14; color: Theme.card
                RowLayout {
                    anchors { fill: parent; leftMargin: 18; rightMargin: 8 } spacing: 12
                    Column { Layout.fillWidth: true; Words { width: parent.width; text: f.modelData.name } Words { visible: !f.modelData.heard; text: "Roblox ignores this one"; color: Theme.dim; font.pixelSize: 12 } }
                    Field { Layout.preferredWidth: 120; implicitHeight: 36; text: f.modelData.value; enabled: f.modelData.heard; onEditingFinished: if (text !== f.modelData.value) App.set("flag", [f.modelData.name, text]) }
                    Push { sign: "bin"; quiet: true; Accessible.name: "Remove"; onClicked: App.set("flag_drop", [f.modelData.name]) }
                }
            }
        }
    }
    Words { visible: !root.shown.length; text: root.look ? "No flag with that name" : "No flags set"; color: Theme.dim }
    Confirm { id: confirm }

    component Sheet: Popup {
        parent: Overlay.overlay; anchors.centerIn: parent; width: 520; padding: 24; modal: true; focus: true
        background: Rectangle { radius: 20; color: Theme.card; border { width: 1; color: Theme.line } }
        Overlay.modal: Rectangle { color: "#a0000000" }
    }
    Sheet {
        id: add
        property string name
        onOpened: { name = ""; value.text = "" }
        contentItem: ColumnLayout {
            spacing: 12
            Words { text: "Add a flag"; strong: true; font.pixelSize: 18 }
            ListView {
                Layout.fillWidth: true; implicitHeight: 260; clip: true; boundsBehavior: Flickable.StopAtBounds
                model: App.state.allowed.filter(n => !App.state.flags.some(f => f.name === n))
                delegate: ItemDelegate { id: d; required property string modelData; width: ListView.view.width; height: 36; background: Rectangle { radius: 9; color: add.name === d.modelData ? Theme.accent : d.hovered ? Theme.hover : "transparent" } contentItem: Words { text: d.modelData; font.pixelSize: 13; color: add.name === d.modelData ? Theme.onAccent : Theme.text } onClicked: { add.name = modelData; value.text = modelData.includes("Flag") ? "true" : ""; value.forceActiveFocus() } }
            }
            Field { id: value; Layout.fillWidth: true; placeholderText: add.name.includes("Int") ? "A whole number" : "true or false"; onAccepted: if (ok.enabled) ok.clicked() }
            Row { Layout.alignment: Qt.AlignRight; spacing: 8; Push { text: "Cancel"; quiet: true; onClicked: add.close() } Push { id: ok; text: "Add"; main: true; enabled: add.name && value.text; onClicked: { App.set("flag", [add.name, value.text]); add.close() } } }
        }
    }
    Sheet {
        id: many
        contentItem: ColumnLayout {
            spacing: 12
            Words { text: "Paste flags as JSON"; strong: true; font.pixelSize: 18 }
            ScrollView { Layout.fillWidth: true; Layout.preferredHeight: 240; TextArea { id: json; color: Theme.text; placeholderText: "{ \"FIntDebugForceMSAASamples\": 4 }"; placeholderTextColor: Theme.dim; font.family: "monospace"; font.pixelSize: 13; background: Rectangle { radius: 12; color: Theme.bg } } }
            Row { Layout.alignment: Qt.AlignRight; spacing: 8; Push { text: "Cancel"; quiet: true; onClicked: many.close() } Push { text: "Take them"; main: true; enabled: json.text; onClicked: App.ask("flag_load", [json.text], r => { many.close(); App.refresh(); App.said(r.taken + " taken" + (r.ignored ? ", " + r.ignored + " left out because Roblox ignores them" : ""), false) }) } }
        }
    }
}
