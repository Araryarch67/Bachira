pragma Singleton
import QtQuick

// The one line to the engine: ask() for something, state for what is set now.
QtObject {
    id: app
    property var state: ({})
    readonly property bool ready: state.version !== undefined
    property string page: firstPage || "play"
    property var _waiting: ({})
    property int _number: 0
    property real part: 0                   // how far an installation is
    property string words: ""
    property bool installing: false
    signal said(string text, bool bad)
    signal alreadyOpen(string place, string server)

    function ask(what, args, done, failed) {
        const n = ++_number
        _waiting[n] = { done: done, failed: failed }
        core.ask(n, what, JSON.stringify(args || []))
    }
    function refresh() { ask("state", [], s => app.state = s) }
    function set(what, args) { ask(what, args, () => refresh(), e => { said(e, true); refresh() }) }
    function play(place, server, instead) {
        if (state.running && !instead) return alreadyOpen(place || "", server || "")
        said("Starting Roblox", false)
        ask("play", [place || "", server || "", !!instead], () => soon.restart())
    }
    function install(what, args) {
        installing = true; part = 0; words = "Starting"
        ask(what || "install", args || [], () => { installing = false; refresh() }, e => { installing = false; said(e, true) })
    }
    property Timer soon: Timer { interval: 2500; onTriggered: app.refresh() }
    property Timer look: Timer {
        interval: 5000; repeat: true; running: Qt.application.state === Qt.ApplicationActive
        onTriggered: app.ask("running", [], r => { if (r !== app.state.running || app.state.stage) app.refresh() }, () => {})
    }
    property Connections line: Connections {
        target: core
        function onAnswered(n, text) {
            const w = app._waiting[n], r = JSON.parse(text)
            delete app._waiting[n]
            if (!w) return
            if (r.error !== undefined) { if (w.failed) w.failed(r.error); else app.said(r.error, true) }
            else if (w.done) w.done(r.ok)
        }
        function onProgress(part, words) { app.part = part; app.words = words }
    }
    Component.onCompleted: refresh()

    property TextEdit clip: TextEdit { visible: false }
    function copy(text, words) { clip.text = text; clip.selectAll(); clip.copy(); said(words || "Copied", false) }
    function invite(place, server) { return "roblox://experiences/start?placeId=" + place + "&gameInstanceId=" + server }
    function time(s) { return s >= 3600 ? Math.floor(s / 3600) + " h " + Math.round(s % 3600 / 60) + " min" : Math.max(1, Math.round(s / 60)) + " min" }
}
