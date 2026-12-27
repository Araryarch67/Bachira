import QtQuick
import QtQuick.Dialogs
import QtQuick.Layouts
import ".."

// Speed, numbers on the picture and quality under one name
Panel {
    id: root
    readonly property var names: App.state.setups.names
    title: "Setups"; note: "Speed, MangoHud, sharper lines and flags under one name, to change all of it at once"
    FileDialog { id: dialog; nameFilters: ["Setups (*.json)"]; onAccepted: App.ask("setup_load", [decodeURIComponent(selectedFile.toString().replace(/^file:\/\//, ""))], n => { App.said(n + " is in your list", false); App.refresh() }) }
    Repeater {
        model: root.names
        Line {
            id: s
            required property string modelData
            required property int index
            name: modelData; note: index === App.state.setups.at ? "In use" : ""
            Push { sign: "bin"; quiet: true; Accessible.name: "Remove"; onClicked: App.set("setup_drop", [s.modelData]) }
            Push { text: "Save as file"; quiet: true; onClicked: App.ask("setup_out", [s.modelData], f => App.said("Saved as " + f, false)) }
            Push { text: "Use"; enabled: s.index !== App.state.setups.at; onClicked: App.set("setup_take", [s.modelData]) }
        }
    }
    RowLayout {
        Layout.fillWidth: true; spacing: 8
        Field { id: called; Layout.fillWidth: true; maximumLength: 40; placeholderText: "Name for how it is set now"; onAccepted: keep.clicked() }
        Push { id: keep; text: "Keep"; sign: "add"; enabled: called.text.trim(); onClicked: if (called.text.trim()) { App.set("setup_keep", [called.text]); called.clear() } }
        Push { text: "From a file"; onClicked: dialog.open() }
    }
}
