import QtQuick
import QtQuick.Layouts
import ".."
import "../parts"

// One button. Which game it will be is chosen in Roblox
Item {
    id: root
    readonly property var look: App.state.look
    property string trouble
    Timer { interval: 180000; repeat: true; running: true; triggeredOnStart: true; onTriggered: App.ask("status", [], r => { if (root) root.trouble = r.words }, () => {}) }
    ColumnLayout {
        anchors.centerIn: parent; width: Math.min(640, parent.width - 64); spacing: 14
        Image { source: dataDir + "/bachira.svg"; sourceSize: Qt.size(260, 260); Layout.preferredWidth: 130; Layout.preferredHeight: 130; Layout.alignment: Qt.AlignHCenter }
        Words { text: App.state.running ? "Roblox is open" : "Ready to play"; font.pixelSize: 30; font.weight: Font.Bold; Layout.alignment: Qt.AlignHCenter }
        Words {
            Layout.alignment: Qt.AlignHCenter; Layout.bottomMargin: 14; color: Theme.dim
            text: App.state.screen[0] + " x " + App.state.screen[1] + " on " + (App.state.nvidia && root.look.card !== "main" ? "NVIDIA" : "the graphics card")
        }
        Rectangle {
            visible: root.trouble; Layout.fillWidth: true; Layout.bottomMargin: 6; implicitHeight: tw.implicitHeight + 24; radius: 14; color: Qt.alpha(Theme.bad, 0.14)
            Words { id: tw; anchors { left: parent.left; right: parent.right; verticalCenter: parent.verticalCenter; margins: 16 } horizontalAlignment: Text.AlignHCenter; wrapMode: Text.WordWrap; text: root.trouble + ". It is not your computer" }
        }
        Push { Layout.alignment: Qt.AlignHCenter; implicitHeight: 54; implicitWidth: 240; main: !App.state.running; sign: App.state.running ? "stop" : "play"; text: App.state.running ? "Close Roblox" : "Open Roblox"; onClicked: App.state.running ? confirm.ask("Close Roblox?", "You leave the game you are in.", "Close it", () => App.set("stop", [])) : App.play() }
        Panel {
            Layout.topMargin: 22
            Line { visible: App.state.setups.names.length > 0; name: "Setup"; Choose { implicitWidth: 230; model: [...(App.state.setups.at < 0 ? [{ id: "", name: "Your own mix" }] : []), ...App.state.setups.names.map(n => ({ id: n, name: n }))]; current: App.state.setups.names[App.state.setups.at] || ""; onPicked: id => { if (id) App.set("setup_take", [id]) } } }
            Line { visible: App.state.managed; name: "Quality"; Pick { options: App.state.sets.map(s => s.name); at: App.state.sets.findIndex(s => s.id === App.state.set); onPicked: i => App.set("together", [App.state.sets[i].id]) } }
            Line { visible: App.state.crisp_there; name: "Sharper lines"; note: "While Roblox is fullscreen"; Pick { options: ["Off", "Soft", "Strong"]; at: ["off", "soft", "strong"].indexOf(root.look.crisp); onPicked: i => App.set("look", ["crisp", ["off", "soft", "strong"][i]]) } }
            Line { visible: App.state.hud_there; name: "MangoHud"; Pick { options: App.state.huds.map(h => h.name); at: App.state.huds.findIndex(h => h.id === root.look.hud); onPicked: i => App.set("look", ["hud", App.state.huds[i].id]) } }
        }
        Words { visible: App.state.running; Layout.alignment: Qt.AlignHCenter; text: "Changes count from the next start of Roblox"; color: Theme.dim; font.pixelSize: 13 }
    }
    Confirm { id: confirm }
}
