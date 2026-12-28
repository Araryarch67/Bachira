import QtQuick
import QtQuick.Shapes

// Drawn here, so no icon font has to be installed. 24 by 24.
Item {
    id: root
    property string name
    property color color: "white"
    property real size: 20
    readonly property var signs: ({
        play: "M7 4.5 19 12 7 19.5Z", picture: "M3 5h18v14H3ZM3 16l5-5 4 4 3-3 6 6M15.5 9.5h.01", look: "M4 20 14.5 9.5M13 4l1 3 3 1-3 1-1 3-1-3-3-1 3-1ZM19 13l.6 1.8 1.9.7-1.9.7L19 18l-.6-1.8-1.9-.7 1.9-.7Z",
        upkeep: "M3 12h4l2.500-6 5 12 2.500-6h4", settings: "M4 7h9M17 7h3M4 17h3M11 17h9M15 5v4M9 15v4", search: "M10.5 4a6.5 6.5 0 1 1 0 13 6.5 6.5 0 0 1 0-13ZM15.5 15.5 20 20", close: "M6 6l12 12M18 6 6 18", back: "M14 6l-6 6 6 6",
        pin: "M12 4l2.4 5 5.6.8-4 3.9.9 5.5L12 16.6 7.1 19.2l.9-5.5-4-3.9 5.6-.8Z", servers: "M4 5h16v5H4ZM4 14h16v5H4ZM7.5 7.5h.01M7.5 16.5h.01", stop: "M7 7h10v10H7Z", people: "M9 11a3 3 0 1 0 0-6 3 3 0 0 0 0 6ZM3 19c0-3 2.5-5 6-5s6 2 6 5M16 5.5a3 3 0 0 1 0 5M17.5 14.3c2 .7 3.5 2.4 3.5 4.7",
        studio: "M12 3l8 4.500v9L12 21l-8-4.500v-9ZM4 7.500l8 4.500 8-4.500M12 12v9",
        add: "M12 5v14M5 12h14", bin: "M5 7h14M10 7V4h4v3M7 7l1 13h8l1-13", check: "M5 12.5l4.5 4.5L19 7.5", down: "M6 9l6 6 6-6", swap: "M9 7l-5 5 5 5M15 7l5 5-5 5", activity: "M12 4a8 8 0 1 1 0 16 8 8 0 0 1 0-16ZM12 8v4.5l3 2", flags: "M6 21V4M6 5h11l-2.5 3.5L17 12H6", menu: "M4 4h6v6H4ZM14 4h6v6h-6ZM4 14h6v6H4ZM17 14v6M14 17h6", link: "M10 14a4 4 0 0 0 5.7 0l3-3A4 4 0 0 0 13 5.300l-1 1M14 10a4 4 0 0 0-5.700 0l-3 3A4 4 0 0 0 11 18.700l1-1", folder: "M3 6h6l2 2h10v11H3Z", edit: "M4 20l1-4L16 5l3 3L8 19Z", get: "M12 4v11M7 10.5l5 5 5-5M5 20h14", again: "M19 12a7 7 0 1 1-2-4.9M19 4v4h-4" })
    property bool filled: name === "play" || name === "stop"
    implicitWidth: size; implicitHeight: size
    Shape {
        width: 24; height: 24; scale: root.size / 24; transformOrigin: Item.TopLeft; preferredRendererType: Shape.CurveRenderer
        ShapePath {
            strokeColor: root.color; strokeWidth: 1.8; fillColor: root.filled ? root.color : "transparent"; capStyle: ShapePath.RoundCap; joinStyle: ShapePath.RoundJoin
            PathSvg { path: root.signs[root.name] || "" }
        }
    }
}
