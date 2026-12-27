import QtQuick
import QtQuick.Layouts
import ".."
import "../parts"

// Keeping Sober and Roblox well: what is wrong, which version, and starting over
Page {
    id: root
    title: "Upkeep"
    note: "When Roblox is slow, or does not start."
    property var found: []
    property var versions: ({ all: [], at: "" })
    property string trouble
    property string chosen: versions.at
    readonly property string busy: App.installing ? App.words + "  " + Math.round(App.part * 100) + "%" : ""
    function look() { App.ask("checkup", [], r => { if (root) root.found = r }) }
    function ask() { App.ask("versions", [], r => { if (root) { root.versions = r; root.chosen = r.at; root.trouble = "" } }, e => { if (root) root.trouble = e }) }
    function mend(f) {
        const go = () => App.install("mend", [f.id])
        if (f.id === "room") confirm.ask("Empty it?", "Games load slower the first time after this, because Roblox fetches their pictures and sounds again.", "Empty it", go)
        else go()
    }
    Component.onCompleted: { look(); ask() }
    Connections { target: App; function onInstallingChanged() { if (!App.installing) { root.look(); root.ask() } } }
    head: [ Push { text: "Look again"; sign: "again"; quiet: true; onClicked: root.look() } ]

    Panel {
        title: "Checkup"; note: root.busy || (root.found.length && root.found.every(f => f.good) ? "Everything looks fine" : "")
        Repeater {
            model: root.found
            RowLayout {
                id: f
                required property var modelData
                Layout.fillWidth: true; spacing: 14
                Rectangle { width: 28; height: 28; radius: 14; color: Qt.alpha(f.modelData.good ? Theme.good : Theme.bad, 0.18); Icon { anchors.centerIn: parent; size: 16; name: f.modelData.good ? "check" : "close"; color: f.modelData.good ? Theme.good : Theme.bad } }
                Line { name: f.modelData.name; note: f.modelData.note; Push { visible: f.modelData.fix; text: f.modelData.fix; main: !f.modelData.good; enabled: !App.installing; onClicked: root.mend(f.modelData) } }
            }
        }
    }
    Panel {
        title: "Sober"; note: App.state.held ? "An earlier version is in use. Bachira leaves it alone until you press Update" : ""
        Line { name: "Keep it up to date"; note: "After a game, never before one"; Toggle { checked: App.state.prefs.fresh; onToggled: App.set("prefer", ["fresh", checked]) } }
        Line { name: "Newest version"; note: root.busy || "Sober fetches new versions of Roblox by itself when it opens"; Push { text: "Update"; enabled: !App.installing; onClicked: App.install("update") } }
        Line {
            name: "Another version"; note: root.trouble || "For when the newest one does not work for you. Your system may ask for your password"
            Choose { implicitWidth: 230; enabled: root.versions.all.length > 0; model: root.versions.all; current: root.chosen; onPicked: id => root.chosen = id }
            Push { text: "Change"; enabled: !App.installing && root.chosen !== root.versions.at; onClicked: confirm.ask("Change the version of Sober?", "Settings and your login stay. A version that is too old may be turned away by Roblox.", "Change it", () => App.install("version", [root.chosen])) }
        }
    }
    Panel {
        title: "Roblox"
        Line { name: "Fetch Roblox anew"; note: "For when it does not start any more. You stay signed in"; Push { text: "Fetch anew"; onClicked: confirm.ask("Fetch Roblox anew?", "The next start takes longer, because Sober fetches the whole of Roblox again.", "Fetch anew", () => App.set("again", [])) } }
        Line { name: "Roblox Studio"; note: "For making games. Runs in Vinegar, which is fetched from Flathub when it is missing"; Push { text: "Open Studio"; enabled: !App.installing; onClicked: App.install("studio") } }
        Line { name: "Something is wrong"; note: "Writes a file with your settings and what the last start said. No login, no names"; Push { text: "Logs"; quiet: true; onClicked: App.ask("open", ["logs"]) } Push { text: "Make a report"; onClicked: App.ask("report", [], f => App.said("Saved as " + f, false)) } }
    }
    Confirm { id: confirm }
}
