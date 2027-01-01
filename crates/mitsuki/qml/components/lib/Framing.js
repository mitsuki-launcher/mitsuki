.pragma library

function parse(json) {
    return json ? JSON.parse(json) : { x: 0.5, y: 0.5, zoom: 1 }
}

function place(frame, art, view) {
    if (art.width <= 0 || art.height <= 0) return Qt.rect(0, 0, view.width, view.height)
    const scale = Math.max(view.width / art.width, view.height / art.height) * frame.zoom
    const width = art.width * scale
    const height = art.height * scale
    return Qt.rect(view.width / 2 - frame.x * width, view.height / 2 - frame.y * height, width, height)
}
