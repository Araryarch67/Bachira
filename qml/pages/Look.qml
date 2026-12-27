import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Dialogs
import QtQuick.Layouts
import ".."
import "../parts"

Page {
    id: root
    title: "Look"
    head: [ Push { text: "Put everything back"; sign: "again"; quiet: true; onClicked: confirm.ask("Put everything back?", "Font, pointer, emoji and sounds are Roblox's own again. Packs stay in the list, turned off.", "Put back", () => App.set("back", [])) } ]
    note: "Your own letters, pointer and sounds. Roblox's own files stay as they are, so everything can go back."
    readonly property var mods: App.state.mods
    property var then
    function file(name, kinds, f) { dialog.title = name; dialog.nameFilters = kinds; then = f; dialog.open() }
    FileDialog { id: dialog; onAccepted: root.then(decodeURIComponent(selectedFile.toString().replace(/^file:\/\//, ""))) }

    Panel {
        title: "Font"; note: "Emoji and other alphabets keep theirs"
        RowLayout {
            Layout.fillWidth: true; spacing: 12
            Words { Layout.fillWidth: true; text: "The quick brown fox jumps over 13 lazy bees"; font.pixelSize: 20; font.family: root.mods.font || Qt.application.font.family }
            Push { visible: root.mods.font; text: "Roblox's own"; quiet: true; onClicked: App.set("font", [""]) }
            Push { text: root.mods.font || "Choose a font"; onClicked: fonts.open() }
        }
    }
    Panel {
        title: "Pointer"
        RowLayout {
            Layout.fillWidth: true
            Pick {
                options: ["Roblox's own", "The desktop's", "2006", "2013", "A picture"]
                at: root.mods.extras.pointer ? (root.mods.extras.pointer === "2006" ? 2 : 3) : root.mods.pointer === "" ? 0 : root.mods.pointer === "desktop" ? 1 : 4
                onPicked: i => i === 4 ? root.file("A pointer, 64 by 64, its tip in the middle", ["PNG pictures (*.png)"], f => App.set("pointer", [f])) : i > 1 ? App.set("extra", ["pointer", options[i]]) : App.set("pointer", [i ? "desktop" : ""])
            }
            Words { Layout.fillWidth: true; leftPadding: 12; color: Theme.dim; text: root.mods.pointer && root.mods.pointer !== "desktop" ? root.mods.pointer : "" }
        }
    }
    Panel {
        title: "From the old days"; note: "Fetched from the Corestrap project when you turn one on"
        Line { name: "Emoji"; Pick { readonly property var kinds: ["", "11", "10", "8", "cat"]; options: ["Roblox's own", "Windows 11", "Windows 10", "Windows 8", "Cats"]; at: Math.max(0, kinds.indexOf(root.mods.extras.emoji || "")); onPicked: i => App.set("extra", ["emoji", kinds[i]]) } }
        Line { name: "Old avatar editor"; note: "Its background from before 2020"; Toggle { checked: !!root.mods.extras.avatar; onToggled: App.set("extra", ["avatar", checked ? "on" : ""]) } }
        Line { name: "Old character sounds"; note: "Walking and jumping as before 2014"; Toggle { checked: !!root.mods.extras.sounds; onToggled: App.set("extra", ["sounds", checked ? "on" : ""]) } }
    }
    Panel {
        title: "Packs"; note: "Mods from others as a .zip with a folder called content in it, such as skies and textures. The lowest one wins."
        Repeater {
            model: root.mods.packs
            Line {
                id: k
                required property var modelData
                name: modelData.name; note: modelData.files + (modelData.files === 1 ? " file" : " files")
                Toggle { checked: k.modelData.on; anchors.verticalCenter: parent.verticalCenter; onToggled: App.set("pack_on", [k.modelData.id, checked]) }
                Push { sign: "bin"; quiet: true; Accessible.name: "Remove"; onClicked: confirm.ask("Remove " + k.modelData.name + "?", "The pack leaves Bachira. The .zip you added it from is not touched.", "Remove", () => App.set("pack_drop", [k.modelData.id])) }
            }
        }
        Row { spacing: 8; Push { text: "Add a pack"; sign: "add"; onClicked: root.file("Choose a pack", ["Packs (*.zip)"], f => App.set("pack", [f])) } Push { text: "Open the folder"; sign: "folder"; quiet: true; onClicked: App.ask("open", ["mods"]) } }
    }
    Panel {
        title: "Sounds"; note: "Not certain to be heard: the Roblox that Sober runs is the one for Android, and it brings no sound files of its own to stand in for"
        Repeater {
            model: root.mods.sounds
            Line {
                id: s
                required property var modelData
                name: modelData.name; note: modelData.file || "Roblox's own"
                Push { visible: s.modelData.file; text: "Undo"; quiet: true; onClicked: App.set("sound", [s.modelData.id, ""]) }
                Push { text: "Choose"; onClicked: root.file("A sound for: " + s.modelData.name, ["Sounds (*.ogg *.mp3)"], f => App.set("sound", [s.modelData.id, f])) }
            }
        }
    }
    Confirm { id: confirm }

    Popup {
        id: fonts
        parent: Overlay.overlay; anchors.centerIn: parent; width: 460; height: Math.min(600, parent.height - 80); padding: 20; modal: true; focus: true
        onOpened: find.forceActiveFocus()
        background: Rectangle { radius: 20; color: Theme.card; border { width: 1; color: Theme.line } }
        Overlay.modal: Rectangle { color: "#a0000000" }
        contentItem: ColumnLayout {
            spacing: 12
            TextField { id: find; Layout.fillWidth: true; implicitHeight: 42; leftPadding: 14; color: Theme.text; placeholderText: "Search fonts"; placeholderTextColor: Theme.dim; background: Rectangle { radius: 12; color: Theme.bg; border { width: 1; color: find.activeFocus ? Theme.accent : Theme.line } } }
            ListView {
                Layout.fillWidth: true; Layout.fillHeight: true; clip: true; boundsBehavior: Flickable.StopAtBounds
                model: fonts.opened ? Qt.fontFamilies().filter(f => f.toLowerCase().includes(find.text.toLowerCase())) : []
                ScrollBar.vertical: ScrollBar { }
                delegate: ItemDelegate {
                    id: f
                    required property string modelData
                    width: ListView.view.width; height: 44
                    background: Rectangle { radius: 10; color: f.hovered ? Theme.hover : "transparent" }
                    contentItem: Words { text: f.modelData; font.family: f.modelData; font.pixelSize: 16; color: f.modelData === root.mods.font ? Theme.accent : Theme.text }
                    onClicked: { fonts.close(); App.set("font", [modelData]) }
                }
            }
        }
    }
}
