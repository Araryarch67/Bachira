import QtQuick
import QtQuick.Controls.Basic
import "."
import "parts"

// The small window while Roblox starts. With a game to go to it asks first, because another one is open.
ApplicationWindow {
    id: win
    readonly property var prefs: App.state.prefs || ({ start: "honey", title: "", icon: "", back: "" })
    readonly property string style: asking && prefs.start === "off" ? "honey" : prefs.start
    property bool asking: askPlace !== ""
    property int stage: 0
    readonly property string words: asking ? "Roblox is open already. Leave that game?" : ["Asking Sober", "Opening Sober", "Loading Roblox", "Ready"][stage]
    readonly property string name: prefs.title || (asking ? "Go to another game" : "Starting Roblox")
    readonly property url icon: prefs.icon ? "file://" + prefs.icon : dataDir + "/bachira.svg"
    readonly property var size: ({ honey: [420, 300], strip: [460, 96], black: [640, 380], classic: [420, 170] })[style] || [420, 300]
    readonly property color ink: style === "classic" ? "#1d1d1d" : style === "black" ? "#ffffff" : prefs.back ? "#fbf6ea" : Theme.text
    title: name; flags: Qt.Dialog | Qt.FramelessWindowHint; visible: false
    // one fixed size, so that tiling desktops let it float
    function fit() { maximumWidth = minimumWidth = width = size[0]; maximumHeight = minimumHeight = height = size[1]; visible = true }
    Connections { target: App; function onReadyChanged() { Qt.callLater(win.fit) } }
    color: style === "classic" ? "#f0f0f0" : style === "black" ? "#0a0a0c" : Theme.bg

    Timer { interval: 500; repeat: true; triggeredOnStart: true; running: App.ready && !win.asking; onTriggered: App.ask("stage", [], s => { win.stage = Math.max(win.stage, s); if (s === 3) done.start() }) }
    Timer { id: done; interval: 700; onTriggered: Qt.quit() }
    Timer { running: !win.asking; interval: 45000; onTriggered: Qt.quit() }
    Image { anchors.fill: parent; visible: win.prefs.back; source: win.prefs.back ? "file://" + win.prefs.back : ""; fillMode: Image.PreserveAspectCrop; Rectangle { anchors.fill: parent; color: "#990b0a07" } }

    component Bar: Rectangle {
        property color fill: Theme.accent
        height: 6; radius: 3; color: Qt.alpha(win.ink, 0.15); clip: true; visible: !win.asking
        Rectangle { height: parent.height; radius: parent.radius; color: parent.fill; width: parent.width * (win.stage + 0.5) / 3.5; Behavior on width { NumberAnimation { duration: 600; easing.type: Easing.OutCubic } } }
    }
    component Buttons: Row {
        spacing: 8
        Push { text: win.asking ? "Stay" : "Cancel"; quiet: true; ink: win.ink; onClicked: win.asking ? Qt.quit() : App.ask("stop", [], () => Qt.quit()) }
        Push { visible: win.asking; text: "Go there"; main: true; onClicked: { win.asking = false; App.ask("play", [askPlace, askServer, true, false], () => {}, e => Qt.quit()) } }
    }
    Column {
        visible: win.style === "honey" || win.style === "black"; anchors.centerIn: parent; width: parent.width - 72; spacing: 12
        Image { anchors.horizontalCenter: parent.horizontalCenter; source: win.icon; sourceSize: Qt.size(160, 160); width: 80; height: 80; fillMode: Image.PreserveAspectFit }
        Words { anchors.horizontalCenter: parent.horizontalCenter; text: win.name; color: win.ink; font.pixelSize: 21; font.weight: Font.Bold }
        Words { anchors.horizontalCenter: parent.horizontalCenter; text: win.words; color: Qt.alpha(win.ink, 0.75) }
        Bar { width: parent.width; fill: win.style === "black" ? "#ffffff" : Theme.accent }
        Buttons { anchors.horizontalCenter: parent.horizontalCenter }
    }
    Item {
        visible: win.style === "strip"; anchors { fill: parent; margins: 18 }
        Image { id: si; anchors.verticalCenter: parent.verticalCenter; source: win.icon; sourceSize: Qt.size(96, 96); width: 48; height: 48; fillMode: Image.PreserveAspectFit }
        Column { anchors { left: si.right; leftMargin: 14; right: sb.left; rightMargin: 8; verticalCenter: parent.verticalCenter } spacing: 7; Words { width: parent.width; text: win.name; color: win.ink; strong: true } Words { visible: win.asking; width: parent.width; text: "Another game is open"; color: win.ink; font.pixelSize: 12 } Bar { width: parent.width } }
        Buttons { id: sb; anchors { right: parent.right; verticalCenter: parent.verticalCenter } }
    }
    Item {
        visible: win.style === "classic"; anchors { fill: parent; margins: 20 }
        Image { id: ci; source: win.icon; sourceSize: Qt.size(96, 96); width: 44; height: 44; fillMode: Image.PreserveAspectFit }
        Words { anchors { left: ci.right; leftMargin: 14; verticalCenter: ci.verticalCenter; right: parent.right } text: win.asking ? win.words : win.name + "..."; color: win.ink }
        Rectangle { visible: !win.asking; y: 60; width: parent.width; height: 20; color: "#ffffff"; border { width: 1; color: "#a8a8a8" } Rectangle { x: 2; y: 2; height: 16; width: (parent.width - 4) * (win.stage + 0.5) / 3.5; color: "#3aa53a" } }
        Buttons { anchors { right: parent.right; bottom: parent.bottom } }
    }
    Shortcut { sequence: "Escape"; onActivated: Qt.quit() }
}
