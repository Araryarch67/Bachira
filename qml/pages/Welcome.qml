import QtQuick
import QtQuick.Layouts
import ".."
import "../parts"

// Shown until Roblox is here and signed in
Item {
    id: root
    readonly property string stage: App.state.stage
    readonly property int at: ["flatpak", "sober", "roblox", "login"].indexOf(stage)
    readonly property var steps: [
        { name: "Get Sober", note: "The program that runs Roblox on Linux. From Flathub, no password needed" },
        { name: "Get Roblox", note: "Sober opens and fetches Roblox. What it asks there is yours to answer" },
        { name: "Sign in", note: "In Roblox itself. Bachira never sees your password" }]
    ColumnLayout {
        anchors.centerIn: parent; width: Math.min(560, parent.width - 64); spacing: 14
        Image { source: dataDir + "/bachira.svg"; sourceSize: Qt.size(192, 192); Layout.preferredWidth: 96; Layout.preferredHeight: 96; Layout.alignment: Qt.AlignHCenter }
        Words { text: "Let's get Roblox"; font.pixelSize: 28; font.weight: Font.Bold; Layout.alignment: Qt.AlignHCenter; Layout.bottomMargin: 10 }
        Repeater {
            model: root.steps
            Rectangle {
                id: s
                required property var modelData
                required property int index
                readonly property bool done: index < root.at - 1
                readonly property bool now: index === Math.max(0, root.at - 1)
                Layout.fillWidth: true; implicitHeight: 74; radius: Theme.radius; color: Theme.card; border { width: now ? 2 : 0; color: Theme.accent }
                RowLayout {
                    anchors { fill: parent; margins: 16 } spacing: 16
                    Rectangle { width: 34; height: 34; radius: 17; color: s.done || s.now ? Theme.accent : Theme.hover; Icon { visible: s.done; anchors.centerIn: parent; name: "check"; color: Theme.onAccent } Words { visible: !s.done; anchors.centerIn: parent; text: s.index + 1; strong: true; color: s.now ? Theme.onAccent : Theme.dim } }
                    Column { Layout.fillWidth: true; spacing: 2; Words { text: s.modelData.name; strong: true } Words { width: parent.width; text: s.modelData.note; color: Theme.dim; font.pixelSize: 13 } }
                }
            }
        }
        Rectangle { visible: App.installing; Layout.fillWidth: true; height: 8; radius: 4; color: Theme.hover; Rectangle { height: 8; radius: 4; width: parent.width * App.part; color: Theme.accent; Behavior on width { NumberAnimation { duration: 200 } } } }
        Words { visible: App.installing; text: App.words + "  " + Math.round(App.part * 100) + "%"; color: Theme.soft; Layout.alignment: Qt.AlignHCenter }
        Words { visible: root.stage === "flatpak"; Layout.fillWidth: true; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.WordWrap; color: Theme.soft; text: "flatpak is missing on this computer. " + (App.state.how ? "Run this in a terminal, then come back:\n" + App.state.how : "Install it with the program store of your system.") }
        Push { visible: root.stage !== "flatpak" && !App.installing; main: true; Layout.alignment: Qt.AlignHCenter; Layout.topMargin: 8; implicitHeight: 46; sign: root.stage === "sober" ? "get" : "play"; text: root.stage === "sober" ? "Get Sober" : root.stage === "roblox" ? "Open Sober" : "Open Roblox and sign in"; onClicked: root.stage === "sober" ? App.install() : App.play() }
    }
}
