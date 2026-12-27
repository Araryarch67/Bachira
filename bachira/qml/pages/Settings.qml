import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Dialogs
import QtQuick.Layouts
import ".."
import "../parts"

Page {
    id: root
    title: "Settings"
    readonly property var prefs: App.state.prefs
    readonly property var speeds: [0, ...App.state.speeds]
    readonly property var styles: ["off", "honey", "strip", "black", "classic"]
    property string picks
    FileDialog { id: dialog; nameFilters: ["Pictures (*.png *.jpg *.jpeg *.webp *.svg)"]; onAccepted: App.set("prefer", [root.picks, decodeURIComponent(selectedFile.toString().replace(/^file:\/\//, ""))]) }
    component Switch_: Line { id: sw; property string key; Toggle { checked: root.prefs[sw.key]; onToggled: App.set("prefer", [sw.key, checked]) } }

    Panel {
        title: "Speed"
        Line { name: "Pictures per second"; note: "At most this many. Fewer keep the laptop cooler"; Pick { options: root.speeds.map(n => n ? String(n) : "No limit"); at: root.speeds.indexOf(App.state.look.fps); onPicked: i => App.set("look", ["fps", root.speeds[i]]) } }
        Line { visible: App.state.quick > 0; name: "Low latency"; note: "Holds " + App.state.quick + " pictures per second, so that none wait in line. Needs Bachira's frame"; Toggle { checked: App.state.look.quick; onToggled: App.set("look", ["quick", checked]) } }
        Line { visible: App.state.nvidia; name: "Graphics card"; note: App.state.card ? "Last time: " + App.state.card : ""; Pick { options: ["NVIDIA", "The saving one"]; at: App.state.look.card === "main" ? 1 : 0; onPicked: i => App.set("look", ["card", i ? "main" : "auto"]) } }
    }
    Panel {
        title: "Numbers on the picture"; note: "MangoHud, beside the game and not in it. " + (App.state.hud_there ? "Needs Bachira's frame" : "Not installed yet: it is called mangohud")
        Line { name: "Show"; Pick { enabled: App.state.hud_there; opacity: enabled ? 1 : 0.5; options: App.state.huds.map(h => h.name); at: App.state.huds.findIndex(h => h.id === App.state.look.hud); onPicked: i => App.set("look", ["hud", App.state.huds[i].id]) } }
    }
    Panel {
        title: "Sound"; visible: App.state.sound.speaker.devices.length > 1
        Line { name: "Speakers"; note: "Roblox can use other ones than your music"; Choose { model: App.state.sound.speaker.devices; current: App.state.sound.speaker.at; onPicked: id => App.set("sound_pick", ["speaker", id]) } }
        Line { name: "Microphone"; note: "For voice chat"; Choose { model: App.state.sound.mic.devices; current: App.state.sound.mic.at; onPicked: id => App.set("sound_pick", ["mic", id]) } }
    }
    Panel {
        title: "Starting"
        Line { name: "Links on roblox.com"; note: "The Play button in the browser starts Roblox with Bachira's picture"; Toggle { checked: App.state.links; onToggled: App.set("links", [checked]) } }
        Switch_ { key: "confirm"; name: "Ask before leaving a game"; note: "When another one is started while Roblox is open" }
        Line { name: "Start window"; note: "Shown while Roblox loads"; Pick { options: ["None", "Honey", "Strip", "Black", "Classic"]; at: root.styles.indexOf(root.prefs.start); onPicked: i => App.set("prefer", ["start", root.styles[i]]) } }
        Line { visible: root.prefs.start !== "off"; name: "Its title"; Field { width: 240; text: root.prefs.title; placeholderText: "Starting Roblox"; onEditingFinished: if (text !== root.prefs.title) App.set("prefer", ["title", text]) } }
        Line { visible: root.prefs.start !== "off"; name: "Its icon"; Push { visible: root.prefs.icon; text: "Undo"; quiet: true; onClicked: App.set("prefer", ["icon", ""]) } Push { text: root.prefs.icon ? "Change" : "Choose"; onClicked: { root.picks = "icon"; dialog.open() } } }
        Line { visible: root.prefs.start !== "off"; name: "Its background"; Push { visible: root.prefs.back; text: "Undo"; quiet: true; onClicked: App.set("prefer", ["back", ""]) } Push { text: root.prefs.back ? "Change" : "Choose"; onClicked: { root.picks = "back"; dialog.open() } } }
    }
    Panel {
        title: "While you play"
        Switch_ { key: "tell"; name: "Say which server"; note: "A notification when you join: public or private" }
        Switch_ { key: "place"; name: "With its place"; note: "Asks ipinfo.io where the server stands" }
    }
    Panel {
        title: "Programs beside Roblox"; note: "They start together with it, such as a recorder or music"
        Repeater {
            model: App.state.helpers
            Line {
                id: h
                required property var modelData
                required property int index
                name: modelData.name; note: modelData.run + (modelData.close ? "" : "  ·  stays open")
                Toggle { anchors.verticalCenter: parent.verticalCenter; checked: h.modelData.on; onToggled: App.set("helper", [h.index, h.modelData.name, h.modelData.run, h.modelData.close, checked]) }
                Push { sign: "edit"; quiet: true; Accessible.name: "Change"; onClicked: sheet.edit(h.index, h.modelData) }
                Push { sign: "bin"; quiet: true; Accessible.name: "Remove"; onClicked: App.set("helper", [h.index, "", ""]) }
            }
        }
        Push { text: "Add a program"; sign: "add"; onClicked: sheet.edit(-1, { name: "", run: "", close: true, on: true }) }
    }
    Panel {
        title: "Roblox"; visible: App.state.switches.length > 0
        Repeater { model: App.state.switches; Line { id: l; required property var modelData; name: modelData.name; note: modelData.note; Toggle { checked: l.modelData.on; onToggled: App.set("switch", [l.modelData.id, checked]) } } }
    }
    Panel {
        title: "Upkeep"
        Switch_ { key: "fresh"; name: "Keep Sober up to date"; note: "After a game, never before one" }
        Line { name: "Update now"; note: App.installing ? App.words + "  " + Math.round(App.part * 100) + "%" : "Sober fetches new versions of Roblox by itself when it opens"; Push { text: "Update Sober"; enabled: !App.installing; onClicked: App.install("update") } }
        Line { name: "Fetch Roblox anew"; note: "For when it does not start any more. You stay signed in"; Push { text: "Fetch anew"; onClicked: confirm.ask("Fetch Roblox anew?", "The next start takes longer, because Sober fetches the whole of Roblox again.", "Fetch anew", () => App.set("again", [])) } }
        Line { name: "Roblox Studio"; note: "For making games. Runs in Vinegar, which is fetched from Flathub when it is missing"; Push { text: "Open Studio"; enabled: !App.installing; onClicked: App.install("studio") } }
        Line { name: "Something is wrong"; note: "Writes a file with your settings and what the last start said. No login, no names"; Push { text: "Logs"; quiet: true; onClicked: App.ask("open", ["logs"]) } Push { text: "Make a report"; onClicked: App.ask("report", [], f => App.said("Saved as " + f, false)) } }
    }
    Panel {
        title: "Bachira"
        Line { name: "Colors"; Pick { options: App.state.colors.accent ? ["Honey", "Light", "The desktop's"] : ["Honey", "Light"]; at: root.prefs.desktop ? 2 : root.prefs.light ? 1 : 0; onPicked: i => { App.ask("prefer", ["desktop", i === 2]); App.set("prefer", ["light", i === 1]) } } }
    }
    Words { Layout.fillWidth: true; wrapMode: Text.WordWrap; color: Theme.dim; font.pixelSize: 13; text: "Bachira " + App.state.version + ". Roblox runs in Sober, made by VinegarHQ. Bachira belongs to neither Roblox, VinegarHQ nor Corestrap, and it collects nothing." }
    Confirm { id: confirm }

    Popup {
        id: sheet
        property int at: -1
        property bool on: true
        function edit(i, h) { at = i; on = h.on; name.text = h.name; run.text = h.run; closes.checked = h.close; open() }
        parent: Overlay.overlay; anchors.centerIn: parent; width: 460; padding: 24; modal: true; focus: true
        background: Rectangle { radius: 20; color: Theme.card; border { width: 1; color: Theme.line } }
        Overlay.modal: Rectangle { color: "#a0000000" }
        contentItem: ColumnLayout {
            spacing: 12
            Words { text: sheet.at < 0 ? "Add a program" : "Change the program"; strong: true; font.pixelSize: 18 }
            Field { id: name; Layout.fillWidth: true; placeholderText: "Name" }
            Field { id: run; Layout.fillWidth: true; placeholderText: "Command, such as: obs --startreplaybuffer" }
            Line { name: "Close it with Roblox"; Toggle { id: closes } }
            Row { Layout.alignment: Qt.AlignRight; spacing: 8; Push { text: "Cancel"; quiet: true; onClicked: sheet.close() } Push { text: "Save"; main: true; enabled: run.text.trim(); onClicked: { App.set("helper", [sheet.at, name.text, run.text, closes.checked, sheet.on]); sheet.close() } } }
        }
    }
}
