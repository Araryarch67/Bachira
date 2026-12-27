import QtQuick
import QtQuick.Layouts
import QtQuick.Templates as T
import ".."

// A name, a slider and its number. chosen() comes once, when it is let go.
ColumnLayout {
    id: root
    property string name
    property string note
    property real value: 0
    readonly property alias now: s.value
    signal chosen(real value)
    spacing: 6
    onValueChanged: if (!s.pressed) s.value = value
    RowLayout {
        Words { text: root.name; strong: true }
        Words { text: root.note; color: Theme.dim; font.pixelSize: 13; Layout.fillWidth: true }
        Words { text: Math.round(s.value); color: Theme.link; strong: true }
    }
    T.Slider {
        id: s
        Layout.fillWidth: true; implicitHeight: 24; from: 0; to: 100; stepSize: 1
        Component.onCompleted: value = root.value
        onPressedChanged: if (!pressed && value !== root.value) root.chosen(value)
        onMoved: if (!pressed) root.chosen(value)
        HoverHandler { cursorShape: Qt.PointingHandCursor }
        background: Rectangle {
            y: 9; width: s.width; height: 6; radius: 3; color: Theme.hover
            Rectangle { width: s.visualPosition * (s.width - 20) + 10; height: 6; radius: 3; color: Theme.accent }
        }
        handle: Rectangle { x: s.visualPosition * (s.width - 20); y: 2; width: 20; height: 20; radius: 10; color: Theme.accent; border { width: 4; color: s.pressed || s.visualFocus ? Theme.text : Theme.card } }
    }
}
