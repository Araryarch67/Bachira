import QtQuick
import QtQuick.Layouts
import ".."
import "../parts"

// Roblox Studio in Vinegar, and who else may work in it
Page {
    id: root
    title: "Studio"
    note: "Roblox Studio, for making games. It runs in Vinegar."
    property var studio: ({ harnesses: [], sizes: [], renderers: [], switches: [], trouble: "", words: "" })
    readonly property string busy: App.installing ? App.words + "  " + Math.round(App.part * 100) + "%" : ""
    function look() { App.ask("studio_shown", [], r => { if (root) root.studio = r }) }
    function set(what, args) { App.ask(what, args, () => { if (root) root.look() }, e => { App.said(e, true); if (root) root.look() }) }
    property var rights: null
    property string silent
    property bool asking
    readonly property bool reachable: !!root.studio.open && !!root.studio.server
    onReachableChanged: { rights = null; silent = "" }
    // only when asked to: every look is one more program that connects with Studio, and that has made it freeze
    function took(r) { if (root) { root.asking = false; root.silent = ""; root.rights = r } }
    function check() { if (asking) return; asking = true; App.ask("studio_rights", [], took, e => { if (root) { root.asking = false; root.silent = e } }) }
    function allow(id, on) { asking = true; App.ask("studio_allow", [id, on], took, e => { App.said(e, true); if (root) { root.asking = false; root.check() } }) }
    function open() { App.said("Opening Studio", false); App.install("studio") }
    Timer { interval: 4000; repeat: true; running: Qt.application.state === Qt.ApplicationActive; triggeredOnStart: true; onTriggered: root.look() }
    Component.onCompleted: look()
    Connections { target: App; function onInstallingChanged() { if (!App.installing) root.look() } }

    Panel {
        title: "Roblox Studio"
        Line {
            name: root.studio.held ? "Not fully closed" : root.studio.open ? "Studio is open" : root.studio.there ? "Ready" : "Not here yet"
            note: root.busy || root.studio.held || (root.studio.there ? "Vinegar fetches Studio, and keeps it up to date, when it opens" : "Gets Vinegar from Flathub first. No password needed")
            Push { visible: !!root.studio.running || !!root.studio.held; text: "Close"; quiet: true; onClicked: confirm.ask("Close Studio?", "What you have not saved is lost.", "Close it", () => root.set("studio_stop", [])) }
            Push { main: !root.studio.open; sign: root.studio.there ? "play" : "get"; text: !root.studio.there ? "Get Studio" : root.studio.open ? "Open another" : "Open Studio"; enabled: !App.installing; onClicked: root.open() }
        }
        Line { visible: !!root.studio.there; name: "Newest Vinegar"; Push { text: "Update"; enabled: !App.installing; onClicked: App.install("studio_update") } }
        Line { visible: !!root.studio.there; name: "Everything else"; note: "Vinegar's own window, with all of its settings"; Push { text: "Logs"; quiet: true; onClicked: App.ask("open", ["studio_logs"]) } Push { text: "Open Vinegar"; onClicked: App.ask("studio_manage", []) } }
    }
    Panel {
        visible: !!root.studio.there; title: "How it runs"; note: root.studio.trouble || "Counts from the next start of Studio, when Vinegar was closed in between"
        Line { name: "Size"; note: "Of letters and menus"; Choose { implicitWidth: 250; model: root.studio.sizes; current: root.studio.size || ""; onPicked: id => root.set("studio_set", ["size", Number(id)]) } }
        Line { name: "Letters"; note: "As Windows draws them, or in grey only when you see colored edges"; Pick { options: ["Like Windows", "Grey"]; at: root.studio.plain ? 1 : 0; onPicked: i => root.set("studio_set", ["letters", i ? "plain" : "windows"]) } }
        Line { visible: !!root.studio.cards; name: "Graphics card"; Pick { options: ["NVIDIA", "The saving one"]; at: root.studio.saving ? 1 : 0; onPicked: i => root.set("studio_set", ["card", i ? "main" : "auto"]) } }
        Line { name: "Drawing"; note: "Another one can help when the picture flickers or stays black"; Choose { enabled: !root.studio.trouble; implicitWidth: 250; model: root.studio.renderers; current: root.studio.renderer || ""; onPicked: id => root.set("studio_set", ["renderer", id]) } }
        Repeater { model: root.studio.switches; Line { id: l; required property var modelData; name: modelData.name; note: modelData.note; Toggle { enabled: !root.studio.trouble; checked: l.modelData.on; onToggled: root.set("studio_set", [l.modelData.id, checked]) } } }
    }
    Panel {
        visible: !!root.studio.there; title: "AI in Studio (MCP)"; note: "Lets an AI program read and change the place that is open in Studio, and run code in it. Studio brings this itself; Bachira only makes the connection."
        Repeater {
            model: root.studio.harnesses
            Line { id: h; required property var modelData; name: modelData.name; note: modelData.on ? "Connected as roblox-studio. Start it anew while Studio is open" : ""; Toggle { checked: h.modelData.on; onToggled: root.set("studio_tie", [h.modelData.id, checked]) } }
        }
        Line { name: "Another program"; note: "Works with everything that speaks MCP over stdio. This is the entry for its settings, as JSON"; Push { text: "Copy"; onClicked: App.copy(root.studio.words) } }
        Line { name: "Turn it on in Studio"; note: "Once: Assistant, Assistant Settings, MCP Servers, Enable Studio as MCP server." + (root.studio.server ? "" : " Open Studio once first, so that it is fetched.") }
        Line { name: "Save your work first"; note: "With Vinegar from Flathub, Studio has frozen for some people when a program connects. Bachira connects in the way the makers of Vinegar advise" }
    }
    Panel {
        visible: root.reachable; title: "What AI may do"; note: "In the game that is open. Roblox keeps this for each game, and it counts for every AI program that is connected."
        Line {
            name: root.rights ? root.rights.name : root.asking ? "Asking Studio" : "See what is allowed"
            note: root.silent || (!root.rights ? "Asks Studio once. Save your work first" : !root.rights.published ? "Not published yet, so nothing can be allowed or uploaded. In Studio: File, Publish to Roblox. Then look again" : root.rights.asks ? "Published on Roblox" : "Studio lets nobody ask for more. Turn on Allow agents to request permissions there: Start Page, Background agents, Permissions")
            Push { text: root.rights ? "Look again" : "Look"; quiet: !!root.rights; enabled: !root.asking; onClicked: root.check() }
        }
        Repeater {
            model: root.rights ? root.rights.rights : []
            Line {
                id: r; required property var modelData; name: modelData.name; note: modelData.note
                Toggle {
                    enabled: !root.asking && root.rights.asks; checked: r.modelData.on
                    onToggled: checked ? agree.ask("Allow this to AI programs?", r.modelData.name + ": " + r.modelData.note + ". In " + root.rights.name + ", until you turn it off.", "Allow", () => root.allow(r.modelData.id, true)) : root.allow(r.modelData.id, false)
                }
            }
        }
        Line { visible: !!root.rights && root.rights.published; name: "Folders to upload from"; note: root.rights && root.rights.folders.length ? root.rights.folders.join(", ") : "None yet, so files on this computer can not be uploaded. Add one in Studio: Start Page, Background agents, Permissions" }
    }
    Confirm { id: confirm }
    // the switch goes back when it was not agreed to
    Confirm { id: agree; onClosed: if (root.rights) root.rights = Object.assign({}, root.rights) }
}
