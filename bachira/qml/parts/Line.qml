import QtQuick
import QtQuick.Layouts
import ".."

// A setting: name and explanation on the left, the control on the right
RowLayout {
    id: root
    property string name
    property string note
    default property alias control: slot.data
    Layout.fillWidth: true; spacing: 16
    Column {
        Layout.fillWidth: true; spacing: 2
        Words { width: parent.width; text: root.name }
        Words { visible: root.note; width: parent.width; text: root.note; color: Theme.dim; font.pixelSize: 13; wrapMode: Text.WordWrap }
    }
    Row { id: slot; spacing: 8 }
}
