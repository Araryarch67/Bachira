import QtQuick
import QtQuick.Templates as T
import ".."

T.Button {
    id: b
    property string sign
    property bool main: false
    property bool quiet: false
    property color ink: main ? Theme.onAccent : Theme.text
    implicitHeight: 40
    implicitWidth: row.implicitWidth + (text ? 32 : 20)
    opacity: enabled ? 1 : 0.45
    hoverEnabled: true
    HoverHandler { cursorShape: Qt.PointingHandCursor }
    background: Rectangle {
        radius: 12
        color: b.main ? Qt.lighter(Theme.accent, b.hovered ? 1.08 : 1) : b.hovered ? Theme.hover : b.quiet ? "transparent" : Theme.raised
        border { width: b.visualFocus ? 2 : 0; color: Theme.text }
        scale: b.down ? 0.97 : 1
        Behavior on scale { NumberAnimation { duration: 90 } }
        Behavior on color { ColorAnimation { duration: Theme.quick } }
    }
    contentItem: Item {
        Row {
            id: row
            anchors.centerIn: parent; spacing: 8
            Icon { visible: b.sign; name: b.sign; color: b.ink; size: 18; anchors.verticalCenter: parent.verticalCenter }
            Words { visible: b.text; text: b.text; color: b.ink; strong: true; anchors.verticalCenter: parent.verticalCenter }
        }
    }
}
