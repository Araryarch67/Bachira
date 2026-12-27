import QtQuick
import ".."

Text {
    property bool strong: false
    color: Theme.text; font.pixelSize: 14; font.weight: strong ? Font.DemiBold : Font.Normal; textFormat: Text.PlainText; elide: Text.ElideRight; verticalAlignment: Text.AlignVCenter
}
