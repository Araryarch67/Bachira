import QtQuick
import QtQuick.Layouts
import ".."
import "../parts"

// One button. Which game it will be is chosen in Roblox
Item {
    id: root
    readonly property var look: App.state.look
    ColumnLayout {
        anchors.centerIn: parent; width: Math.min(640, parent.width - 64); spacing: 14
        Image { source: dataDir + "/bachira.svg"; sourceSize: Qt.size(260, 260); Layout.preferredWidth: 130; Layout.preferredHeight: 130; Layout.alignment: Qt.AlignHCenter }
        Words { text: App.state.running ? "Roblox is open" : "Ready to play"; font.pixelSize: 30; font.weight: Font.Bold; Layout.alignment: Qt.AlignHCenter }
        Words {
            Layout.alignment: Qt.AlignHCenter; Layout.bottomMargin: 14; color: Theme.dim
            text: root.look.frame ? "Drawn at " + Math.round(App.state.screen[0] * root.look.scale) + " x " + Math.round(App.state.screen[1] * root.look.scale) + " on " + (App.state.nvidia && root.look.card !== "main" ? "NVIDIA" : "the graphics card") : "Bachira's clearer picture is off"
        }
        Push { Layout.alignment: Qt.AlignHCenter; implicitHeight: 54; implicitWidth: 240; main: !App.state.running; sign: App.state.running ? "stop" : "play"; text: App.state.running ? "Close Roblox" : "Open Roblox"; onClicked: App.state.running ? confirm.ask("Close Roblox?", "You leave the game you are in.", "Close it", () => App.set("stop", [])) : App.play() }
        Panel {
            Layout.topMargin: 22
            Line { name: "Picture"; Pick { options: App.state.presets.map(p => p.name); at: root.look.frame ? App.state.presets.findIndex(p => p.id === App.state.preset) : -1; onPicked: i => App.set("preset", [App.state.presets[i].id]) } }
            Line { visible: App.state.hud_there; name: "MangoHud"; Pick { options: App.state.huds.map(h => h.name); at: App.state.huds.findIndex(h => h.id === root.look.hud); onPicked: i => App.set("look", ["hud", App.state.huds[i].id]) } }
        }
        Words { visible: App.state.running; Layout.alignment: Qt.AlignHCenter; text: "Changes count from the next start of Roblox"; color: Theme.dim; font.pixelSize: 13 }
    }
    Confirm { id: confirm }
}
