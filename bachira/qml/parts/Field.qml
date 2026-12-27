import QtQuick
import QtQuick.Controls.Basic
import ".."

TextField {
    id: f
    implicitHeight: 40; leftPadding: 14; rightPadding: 14; color: Theme.text; placeholderTextColor: Theme.dim; font.pixelSize: 14; selectByMouse: true; selectionColor: Theme.accent; selectedTextColor: Theme.onAccent
    background: Rectangle { radius: 12; color: Theme.bg; border { width: f.activeFocus ? 2 : 1; color: f.activeFocus ? Theme.accent : Theme.line } }
}
