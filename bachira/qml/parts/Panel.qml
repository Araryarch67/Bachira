import QtQuick
import QtQuick.Layouts
import ".."

// A card with a title; what is written in it stands below each other
Rectangle {
    id: root
    property string title
    property string note
    default property alias inside: col.data
    Layout.fillWidth: true
    implicitHeight: col.implicitHeight + 40; radius: Theme.radius; color: Theme.card
    ColumnLayout {
        id: col
        anchors { left: parent.left; right: parent.right; top: parent.top; margins: 20 }
        spacing: 16
        Column {
            Layout.fillWidth: true; visible: root.title; spacing: 3
            Words { text: root.title; strong: true; font.pixelSize: 16 }
            Words { visible: root.note; width: parent.width; text: root.note; color: Theme.dim; font.pixelSize: 13; wrapMode: Text.WordWrap }
        }
    }
}
