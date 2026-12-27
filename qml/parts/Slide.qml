import QtQuick
import QtQuick.Templates as T
import ".."

// How much of something, in percent. Tells the number when the hand lets go
T.Slider {
    id: s
    property int at: 100
    signal picked(int percent)
    from: 0; to: 100; stepSize: 5; snapMode: T.Slider.SnapAlways
    implicitWidth: 220; implicitHeight: 28; leftPadding: 10; rightPadding: 10
    Binding on value { value: s.at; when: !s.pressed && !wait.running }
    function tell() { if (Math.round(value) !== at) { wait.restart(); picked(Math.round(value)) } }
    onPressedChanged: if (!pressed) tell()
    onMoved: if (!pressed) tell()
    Timer { id: wait; interval: 1500 }
    HoverHandler { cursorShape: Qt.PointingHandCursor }
    background: Rectangle {
        x: s.leftPadding; y: (s.height - height) / 2; width: s.availableWidth; height: 8; radius: 4; color: Theme.hover
        Rectangle { width: s.visualPosition * parent.width; height: 8; radius: 4; color: Theme.accent }
    }
    handle: Rectangle { x: s.leftPadding + s.visualPosition * s.availableWidth - 10; y: (s.height - 20) / 2; width: 20; height: 20; radius: 10; color: Theme.accent; border { width: s.visualFocus ? 2 : 3; color: s.visualFocus ? Theme.text : Theme.card } }
}
