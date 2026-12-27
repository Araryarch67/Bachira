import QtQuick
import QtQuick.Controls.Basic
import ".."

// One of a list with long names; rows are { id, name }
ComboBox {
    id: c
    property string current
    signal picked(string id)
    implicitWidth: 320; implicitHeight: 40; textRole: "name"; valueRole: "id"
    currentIndex: Math.max(0, (model || []).findIndex(m => m.id === current))
    onActivated: i => picked(model[i].id)
    HoverHandler { cursorShape: Qt.PointingHandCursor }
    background: Rectangle { radius: 12; color: c.hovered ? Theme.hover : Theme.raised; border { width: c.visualFocus ? 2 : 0; color: Theme.text } }
    contentItem: Words { leftPadding: 14; rightPadding: 34; text: c.displayText }
    indicator: Icon { name: "down"; size: 18; color: Theme.soft; anchors { right: parent.right; rightMargin: 12; verticalCenter: parent.verticalCenter } }
    delegate: ItemDelegate {
        id: d
        required property var modelData
        required property int index
        width: c.width - 12; height: 40
        background: Rectangle { radius: 9; color: d.hovered || c.highlightedIndex === d.index ? Theme.hover : "transparent" }
        contentItem: Words { text: d.modelData.name; font.pixelSize: 13; color: d.modelData.id === c.current ? Theme.link : Theme.text }
    }
    popup: Popup {
        y: c.height + 4; width: c.width; padding: 6; height: Math.min(300, contentItem.implicitHeight + 12)
        background: Rectangle { radius: 14; color: Theme.card; border { width: 1; color: Theme.line } }
        contentItem: ListView { clip: true; implicitHeight: contentHeight; model: c.delegateModel; boundsBehavior: Flickable.StopAtBounds }
    }
}
