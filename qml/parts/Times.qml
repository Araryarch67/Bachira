import QtQuick
import QtQuick.Layouts
import ".."

// How long you played: the last seven days, and the games with the most time
Panel {
    id: root
    property var times: ({ week: [], games: [], all: 0 })
    readonly property int most: Math.max(1, ...times.week.map(d => d.seconds))
    readonly property int sum: times.week.reduce((n, d) => n + d.seconds, 0)
    function short(s) { return s >= 3600 ? (s / 3600).toFixed(1) + " h" : Math.max(1, Math.round(s / 60)) + " min" }
    title: "Time played"; note: (sum ? App.time(sum) + " in the last seven days" : "Not played in the last seven days") + "  ·  " + App.time(times.all) + " in all"
    RowLayout {
        Layout.fillWidth: true; spacing: 32
        Row {
            Layout.alignment: Qt.AlignBottom; spacing: 6
            Repeater {
                model: root.times.week
                Column {
                    id: d
                    required property var modelData
                    required property int index
                    width: 44; spacing: 6
                    Item {
                        width: 44; height: 96
                        Rectangle { id: bar; anchors { bottom: parent.bottom; horizontalCenter: parent.horizontalCenter } width: 24; radius: 4; color: d.modelData.seconds ? Theme.accent : Theme.hover; height: d.modelData.seconds ? Math.max(6, 74 * d.modelData.seconds / root.most) : 3 }
                        Words { visible: d.modelData.seconds > 0; anchors { bottom: bar.top; bottomMargin: 4; horizontalCenter: parent.horizontalCenter } text: root.short(d.modelData.seconds); font.pixelSize: 11; color: Theme.soft }
                    }
                    Words { width: 44; horizontalAlignment: Text.AlignHCenter; font.pixelSize: 12; color: Theme.dim; text: d.index === 6 ? "Today" : Qt.locale("en").dayName(new Date(d.modelData.day + "T12:00").getDay(), Locale.ShortFormat) }
                }
            }
        }
        Column {
            Layout.fillWidth: true; Layout.alignment: Qt.AlignTop; spacing: 8
            Repeater {
                model: root.times.games.slice(0, 4)
                RowLayout {
                    id: g
                    required property var modelData
                    width: parent.width; spacing: 10
                    Shot { Layout.preferredWidth: 42; Layout.preferredHeight: 24; radius: 5; source: g.modelData.picture }
                    Words { Layout.fillWidth: true; text: g.modelData.name; font.pixelSize: 13 }
                    Words { text: App.time(g.modelData.seconds); font.pixelSize: 13; color: Theme.soft }
                }
            }
        }
    }
}
