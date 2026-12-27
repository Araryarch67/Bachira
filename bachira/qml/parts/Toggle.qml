import QtQuick
import QtQuick.Templates as T
import ".."

T.Switch {
    id: s
    implicitWidth: 48; implicitHeight: 28
    HoverHandler { cursorShape: Qt.PointingHandCursor }
    indicator: Rectangle {
        anchors.fill: parent; radius: 14; color: s.checked ? Theme.accent : Theme.hover; border { width: s.visualFocus ? 2 : 0; color: Theme.text }
        Behavior on color { ColorAnimation { duration: Theme.quick } }
        Rectangle {
            width: 20; height: 20; radius: 10; y: 4; x: s.checked ? 24 : 4; color: s.checked ? Theme.onAccent : Theme.soft
            Behavior on x { NumberAnimation { duration: Theme.quick; easing.type: Easing.OutCubic } }
        }
    }
}
