pragma Singleton
import QtQuick

// Honey on black. With "Colors of the desktop" on, those of Ararya Shell.
QtObject {
    readonly property var desk: App.state.prefs && App.state.prefs.desktop ? App.state.colors : ({})
    readonly property bool light: !!App.state.prefs && App.state.prefs.light
    readonly property var day: ({"bg": "#f7f2e6", "barBg": "#efe8d7", "container": "#fffdf7", "surface": "#ece4d0", "hover": "#e2d8bf", "text": "#241e10", "textVariant": "#574d38", "dim": "#746950", "accent": "#ffc52e", "accentText": "#1b1504", "critical": "#b3341b"})
    function pick(name, own) { return desk[name] || light && day[name] || own }
    readonly property color link: light && !desk.accent ? "#8a5f00" : accent       // honey is too pale for words on white

    readonly property color bg: pick("bg", "#100e0a")
    readonly property color side: pick("barBg", "#0b0a07")
    readonly property color card: pick("container", "#1a1711")
    readonly property color raised: pick("surface", "#26221a")
    readonly property color hover: pick("hover", "#322d22")
    readonly property color text: pick("text", "#f6f0e2")
    readonly property color soft: pick("textVariant", "#c5bca7")
    readonly property color dim: pick("dim", "#968c77")
    readonly property color accent: pick("accent", "#ffc52e")
    readonly property color onAccent: pick("accentText", "#1b1504")
    readonly property color bad: pick("critical", "#ff8a73")
    readonly property color good: light ? "#3f8f2b" : "#8fd17c"
    readonly property color line: Qt.alpha(text, 0.09)

    readonly property int radius: 16
    readonly property int quick: 140
}
