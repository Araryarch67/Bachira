import QtQuick
import QtQuick.Controls.Basic
import ".."

Popup {
    id: root
    property string title
    property string note
    property string yes: "Yes"
    property var act
    function ask(t, n, y, f) { title = t; note = n; yes = y; act = f; open() }
    parent: Overlay.overlay; anchors.centerIn: parent; width: 400; padding: 24; modal: true; focus: true
    background: Rectangle { radius: 20; color: Theme.card; border { width: 1; color: Theme.line } }
    Overlay.modal: Rectangle { color: "#a0000000" }
    contentItem: Column {
        spacing: 8
        Words { width: parent.width; text: root.title; strong: true; font.pixelSize: 18 }
        Words { width: parent.width; text: root.note; color: Theme.soft; wrapMode: Text.WordWrap; bottomPadding: 12 }
        Row { anchors.right: parent.right; spacing: 8; Push { text: "Cancel"; quiet: true; onClicked: root.close() } Push { text: root.yes; main: true; onClicked: { root.close(); root.act() } } }
    }
}
