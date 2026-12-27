import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import ".."

Flickable {
    id: root
    property string title
    property string note
    property alias head: extra.data
    default property alias inside: body.data
    contentHeight: col.implicitHeight + 56; clip: true; boundsBehavior: Flickable.StopAtBounds
    ScrollBar.vertical: ScrollBar { contentItem: Rectangle { implicitWidth: 6; radius: 3; color: Theme.hover } }
    ColumnLayout {
        id: col
        x: 32; y: 28; width: root.width - 64; spacing: 20
        RowLayout {
            Layout.fillWidth: true; spacing: 12
            Column {
                Layout.fillWidth: true; spacing: 2
                Words { text: root.title; font.pixelSize: 26; font.weight: Font.Bold }
                Words { visible: root.note; text: root.note; color: Theme.dim; width: parent.width }
            }
            Row { id: extra; spacing: 8 }
        }
        ColumnLayout { id: body; Layout.fillWidth: true; spacing: 16 }
    }
}
