import QtQuick
import QtQuick.Templates as T
import ".."

// A few choices beside each other
Rectangle {
    id: root
    property var options: []
    property int at: -1
    signal picked(int index)
    implicitWidth: row.width + 8; implicitHeight: 38; radius: 12; color: Theme.bg
    Row {
        id: row
        x: 4; y: 4; spacing: 2
        Repeater {
            model: root.options
            T.AbstractButton {
                id: o
                required property int index
                required property string modelData
                readonly property bool on: index === root.at
                width: t.implicitWidth + 24; height: 30; hoverEnabled: true
                onClicked: if (!on) root.picked(index)
                HoverHandler { cursorShape: Qt.PointingHandCursor }
                background: Rectangle { radius: 9; color: o.on ? Theme.accent : o.hovered ? Theme.hover : "transparent"; border { width: o.visualFocus ? 2 : 0; color: Theme.text } Behavior on color { ColorAnimation { duration: Theme.quick } } }
                Words { id: t; anchors.centerIn: parent; text: o.modelData; font.pixelSize: 13; strong: o.on; color: o.on ? Theme.onAccent : Theme.soft }
            }
        }
    }
}
