import QtQuick
import QtQuick.Layouts
import ".."
import "../parts"

// The server you are on, and the ones before
Page {
    id: root
    title: "Activity"
    note: "Which servers you were on. This stays on your computer."
    property var now: null
    property var before: []
    property var times: null
    function load() { App.ask("activity", [], r => { if (root) { root.now = r.now; root.before = r.before; root.times = r.times } }) }
    function when(t) { const d = new Date(t * 1000), n = new Date(); return (d.toDateString() === n.toDateString() ? "Today" : Qt.formatDate(d, "d MMM")) + " " + Qt.formatTime(d, "hh:mm") }
    function kind(t) { return t === "private" ? "Private server" : t === "reserved" ? "Reserved server" : "Public server" }
    Component.onCompleted: load()
    Timer { interval: 4000; repeat: true; running: App.state.running; onTriggered: root.load() }
    Connections { target: App; function onStateChanged() { root.load() } }
    head: [ Push { visible: root.before.length || root.times && root.times.all; text: "Forget all"; sign: "bin"; quiet: true; onClicked: App.ask("forget", [], () => root.load()) } ]

    Panel {
        visible: !!root.now
        RowLayout {
            spacing: 20; Layout.fillWidth: true
            Shot { Layout.preferredWidth: 196; Layout.preferredHeight: 110; source: root.now ? root.now.picture : "" }
            ColumnLayout {
                Layout.fillWidth: true; spacing: 4
                Words { text: "Playing now"; color: Theme.link; font.pixelSize: 13; strong: true }
                Words { Layout.fillWidth: true; text: root.now ? root.now.name : ""; font.pixelSize: 21; font.weight: Font.Bold }
                Words { text: root.now ? [root.kind(root.now.type), root.now.where, "since " + root.when(root.now.at)].filter(x => x).join("  ·  ") : ""; color: Theme.dim; Layout.bottomMargin: 6 }
                Row {
                    spacing: 8
                    Push { text: "Copy invite"; sign: "link"; main: true; onClicked: App.copy(App.invite(root.now.place, root.now.server), "Whoever opens this link joins your server") }
                    Push { text: "Copy server ID"; onClicked: App.copy(root.now.server) }
                }
            }
        }
    }
    Times { visible: !!root.times && root.times.all > 0; times: root.times || { week: [], games: [], all: 0 } }
    Column {
        Layout.fillWidth: true; spacing: 6
        Repeater {
            model: root.before
            Rectangle {
                id: s
                required property var modelData
                width: parent.width; height: 72; radius: 14; color: Theme.card
                RowLayout {
                    anchors { fill: parent; leftMargin: 10; rightMargin: 12 } spacing: 14
                    Shot { Layout.preferredWidth: 92; Layout.preferredHeight: 52; radius: 9; source: s.modelData.picture }
                    Column {
                        Layout.fillWidth: true; spacing: 2
                        Words { width: parent.width; text: s.modelData.name; strong: true }
                        Words { width: parent.width; color: Theme.dim; font.pixelSize: 13; text: [root.when(s.modelData.at), App.time(s.modelData.left - s.modelData.at), root.kind(s.modelData.type), s.modelData.where].filter(x => x).join("  ·  ") }
                    }
                    Push { visible: s.modelData.type === "public"; text: "Rejoin"; sign: "again"; onClicked: App.play(s.modelData.place, s.modelData.server) }
                }
            }
        }
    }
    Words { visible: !root.now && !root.before.length && !(root.times && root.times.all); text: "Nothing yet. Servers appear here once you play with Bachira."; color: Theme.dim }
}
