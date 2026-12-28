import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import "."
import "parts"

ApplicationWindow {
    id: win
    width: 1180; height: 780; minimumWidth: 860; minimumHeight: 560; visible: true; title: "Bachira"; color: Theme.bg
    readonly property bool welcome: App.ready && App.state.stage !== ""

    Rectangle {
        id: side
        width: 208; height: parent.height; color: Theme.side
        Row {
            x: 20; y: 24; spacing: 12
            Image { source: dataDir + "/bachira.svg"; sourceSize: Qt.size(80, 80); width: 38; height: 38 }
            Words { text: "Bachira"; font.pixelSize: 20; font.weight: Font.Bold; anchors.verticalCenter: parent.verticalCenter }
        }
        Column {
            visible: !win.welcome; x: 12; y: 92; width: parent.width - 24; spacing: 4
            Repeater {
                model: [["play", "Play"], ["activity", "Activity"], ["flags", "Flags"], ["look", "Look"], ["studio", "Studio"], ["upkeep", "Upkeep"], ["settings", "Settings"]]
                AbstractButton {
                    id: n
                    required property var modelData
                    readonly property bool on: App.page === modelData[0]
                    width: parent.width; height: 44; hoverEnabled: true; Accessible.name: modelData[1]
                    onClicked: App.page = modelData[0]
                    HoverHandler { cursorShape: Qt.PointingHandCursor }
                    background: Rectangle { radius: 13; color: n.on ? Theme.accent : n.hovered ? Theme.raised : "transparent"; border { width: n.visualFocus ? 2 : 0; color: Theme.text } Behavior on color { ColorAnimation { duration: Theme.quick } } }
                    Icon { x: 14; anchors.verticalCenter: parent.verticalCenter; name: n.modelData[0]; color: n.on ? Theme.onAccent : Theme.soft }
                    Words { x: 46; anchors.verticalCenter: parent.verticalCenter; text: n.modelData[1]; strong: n.on; color: n.on ? Theme.onAccent : Theme.soft }
                }
            }
        }
        Rectangle {
            visible: App.ready && App.state.running
            anchors { left: parent.left; right: parent.right; bottom: parent.bottom; margins: 12 } height: 56; radius: 14; color: Theme.card
            Rectangle { id: dot; x: 16; width: 9; height: 9; radius: 5; color: Theme.good; anchors.verticalCenter: parent.verticalCenter }
            Words { anchors { left: dot.right; leftMargin: 10; verticalCenter: parent.verticalCenter } text: "Roblox is open"; font.pixelSize: 13 }
            Push { sign: "stop"; quiet: true; anchors { right: parent.right; rightMargin: 6; verticalCenter: parent.verticalCenter } Accessible.name: "Close Roblox"; onClicked: confirm.ask("Close Roblox?", "You leave the game you are in.", "Close it", () => App.set("stop", [])) }
        }
    }
    Loader {
        anchors { left: side.right; right: parent.right; top: parent.top; bottom: parent.bottom }
        active: App.ready
        source: win.welcome ? "pages/Welcome.qml" : { play: "pages/Play.qml", activity: "pages/Activity.qml", flags: "pages/Flags.qml", look: "pages/Look.qml", studio: "pages/Studio.qml", upkeep: "pages/Upkeep.qml", settings: "pages/Settings.qml" }[App.page]
        onLoaded: arrive.restart()
        NumberAnimation on opacity { id: arrive; from: 0; to: 1; duration: 160 }
    }
    Confirm { id: confirm }
    Connections {
        target: App
        function onAlreadyOpen(place, server) { if (!place) App.said("Roblox is open already", false); else confirm.ask("Roblox is open already", "Close it and go to this game? You leave the one you are in.", "Go there", () => App.play(place, server, true)) }
        function onSaid(text, bad) { toast.text = text; toast.bad = bad; toast.open = true; away.interval = bad ? 6000 : 2600; away.restart() }
        function onReadyChanged() { if (App.state.trouble) App.said(App.state.trouble, true) }
    }
    Rectangle {
        id: toast
        property alias text: tw.text
        property bool bad
        property bool open: false
        anchors { horizontalCenter: parent.horizontalCenter; horizontalCenterOffset: side.width / 2; bottom: parent.bottom; bottomMargin: open ? 24 : -60 }
        width: Math.min(tw.implicitWidth + 40, win.width - side.width - 60); height: tw.height + 24; radius: 14; color: Theme.raised; border { width: 1; color: bad ? Theme.bad : Theme.accent }
        Behavior on anchors.bottomMargin { NumberAnimation { duration: 220; easing.type: Easing.OutCubic } }
        Words { id: tw; anchors.centerIn: parent; width: Math.min(implicitWidth, win.width - side.width - 100); wrapMode: Text.WordWrap }
        Timer { id: away; onTriggered: toast.open = false }
    }
}
