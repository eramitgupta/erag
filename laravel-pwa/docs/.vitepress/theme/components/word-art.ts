/**
 * The closing artwork: a browser window with a phone over its corner, drawn in characters. The
 * window is written in the names of the files the package publishes, the phone in the word
 * "install", with an install arrow on its screen. The text drifts along its shape and flickers
 * softly. Every frame is a pure function of the time.
 */

export type ArtPalette = { muted: string; text: string; accent: string; glow: number }

const WINDOW = 'manifest.json·sw.js·offline.html·logo.png·pwa.php·'
const PHONE_WORD = 'install·'
const GLITCH = '.:-+*·'

const COLS = 84
const ROWS = 30
// Cells are 0.6em wide and 1.25em tall; shapes are measured in units of the art's height.
const ASPECT = (COLS * 0.6) / (ROWS * 1.25)

const hash = (a: number, b = 0) => {
  let x = (a * 374761393 + b * 668265263) | 0
  x = Math.imul(x ^ (x >>> 13), 1274126177)
  return ((x ^ (x >>> 16)) >>> 0) / 4294967296
}

type Kind = 'outline' | 'bar' | 'paper' | 'screen' | 'edge' | 'arrow'
type Cell = { col: number; row: number; kind: Kind; order: number }

const segmentDistance = (px: number, py: number, ax: number, ay: number, bx: number, by: number) => {
  const dx = bx - ax
  const dy = by - ay
  const t = Math.max(0, Math.min(1, ((px - ax) * dx + (py - ay) * dy) / (dx * dx + dy * dy)))
  return Math.hypot(px - (ax + t * dx), py - (ay + t * dy))
}

// The browser window, its title bar, and the phone over its lower right corner.
const WIN = { x0: 0.03, y0: 0.08, x1: 1.02, y1: 0.79 }
const BAR = WIN.y0 + 0.13
const PHONE = { x: 1.05, y: 0.6, w: 0.34, h: 0.74, r: 0.07 }
const LINE = 0.024

/** Whether a point is inside the phone scaled by `s` around its centre. */
const inPhone = (x: number, y: number, s: number) => {
  const hw = (PHONE.w * s) / 2
  const hh = (PHONE.h * s) / 2
  const r = PHONE.r * s
  const dx = Math.max(Math.abs(x - PHONE.x) - (hw - r), 0)
  const dy = Math.max(Math.abs(y - PHONE.y) - (hh - r), 0)
  return dx * dx + dy * dy <= r * r
}

const onArrow = (x: number, y: number) => {
  const { x: cx, y: cy } = PHONE
  return (
    segmentDistance(x, y, cx, cy - 0.17, cx, cy + 0.07) < LINE ||
    segmentDistance(x, y, cx - 0.095, cy - 0.025, cx, cy + 0.07) < LINE ||
    segmentDistance(x, y, cx + 0.095, cy - 0.025, cx, cy + 0.07) < LINE ||
    segmentDistance(x, y, cx - 0.105, cy + 0.12, cx - 0.105, cy + 0.17) < LINE ||
    segmentDistance(x, y, cx - 0.105, cy + 0.17, cx + 0.105, cy + 0.17) < LINE ||
    segmentDistance(x, y, cx + 0.105, cy + 0.17, cx + 0.105, cy + 0.12) < LINE
  )
}

const buildCells = () => {
  const cells: Cell[] = []
  for (let row = 0; row < ROWS; row++) {
    for (let col = 0; col < COLS; col++) {
      const x = ((col + 0.5) / COLS) * ASPECT
      const y = (row + 0.5) / ROWS
      if (inPhone(x, y, 1)) {
        // The speaker at the top of the phone is part of its edge.
        const speaker = segmentDistance(x, y, PHONE.x - 0.04, PHONE.y - PHONE.h * 0.42, PHONE.x + 0.04, PHONE.y - PHONE.h * 0.42) < LINE
        const kind: Kind = onArrow(x, y) ? 'arrow' : speaker || !inPhone(x, y, 0.84) ? 'edge' : 'screen'
        cells.push({ col, row, kind, order: 0 })
        continue
      }
      // A clear ring around the phone separates it from the window behind.
      if (inPhone(x, y, 1.12)) continue
      const inside = x >= WIN.x0 && x <= WIN.x1 && y >= WIN.y0 && y <= WIN.y1
      if (!inside) continue
      const edge = Math.min(x - WIN.x0, WIN.x1 - x, y - WIN.y0, WIN.y1 - y)
      if (edge < LINE) {
        cells.push({ col, row, kind: 'outline', order: 0 })
        continue
      }
      // The title bar: a line under it, and three dots at its left.
      const dots = [0.06, 0.13, 0.2].some((dx) => Math.hypot(x - (WIN.x0 + dx), y - (WIN.y0 + 0.065)) < LINE * 0.8)
      const bar = Math.abs(y - BAR) < LINE * 0.9 || dots
      cells.push({ col, row, kind: bar ? 'bar' : 'paper', order: 0 })
    }
  }
  let windowOrder = 0
  let phoneOrder = 0
  for (const cell of cells) {
    const phone = cell.kind === 'screen' || cell.kind === 'edge' || cell.kind === 'arrow'
    cell.order = phone ? phoneOrder++ : windowOrder++
  }
  return cells
}

const hexToRgb = (hex: string) => {
  const value = hex.trim().replace('#', '')
  const number = parseInt(value, 16)
  return `${(number >> 16) & 255},${(number >> 8) & 255},${number & 255}`
}

export function createWordArt(canvas: HTMLCanvasElement, readPalette: () => ArtPalette) {
  const context = canvas.getContext('2d')
  const cells = buildCells()
  let palette = readPalette()
  let font = 12
  let width = 0
  let height = 0

  const layout = () => {
    const ratio = Math.min(window.devicePixelRatio || 1, 2)
    width = canvas.clientWidth
    font = width / (COLS * 0.6)
    height = font * 1.25 * ROWS
    canvas.style.height = `${height}px`
    canvas.width = Math.round(width * ratio)
    canvas.height = Math.round(height * ratio)
    context?.setTransform(ratio, 0, 0, ratio, 0, 0)
  }

  const draw = (t: number) => {
    if (!context || !width) return
    context.clearRect(0, 0, width, height)
    context.font = `${font}px 'JetBrains Mono', ui-monospace, monospace`
    context.textBaseline = 'middle'
    context.textAlign = 'center'

    const cw = width / COLS
    const ch = height / ROWS
    const muted = hexToRgb(palette.muted)
    const text = hexToRgb(palette.text)
    const accent = hexToRgb(palette.accent)
    // The text drifts along the shape, and a soft band of light sweeps across it.
    const windowShift = Math.floor(t * 2.2)
    const phoneShift = Math.floor(t * 1.4)
    const sweep = ((t * 9) % (COLS + 40)) - 30
    const slow = Math.floor(t * 3)
    const blend = t * 3 - slow
    const glitchFrame = Math.floor(t * 12)

    for (let index = 0; index < cells.length; index++) {
      const cell = cells[index]
      const phone = cell.kind === 'screen' || cell.kind === 'edge' || cell.kind === 'arrow'
      const stream = phone ? PHONE_WORD : WINDOW
      let char = stream[(cell.order + (phone ? phoneShift : windowShift)) % stream.length]
      if (hash(index, glitchFrame) < 0.004) char = GLITCH[Math.floor(hash(index, glitchFrame + 1) * GLITCH.length)]

      // A slow flicker: each cell eases between two random levels three times a second.
      const flicker = hash(index, slow) * (1 - blend) + hash(index, slow + 1) * blend
      // A soft band of light sweeps across on a slant.
      const light = Math.exp(-((cell.col - cell.row * 0.6 - sweep) ** 2) / 40)

      let color = muted
      let alpha: number
      switch (cell.kind) {
        case 'outline':
          color = text
          alpha = 0.42 + flicker * 0.3 + light * 0.3
          break
        case 'bar':
          color = text
          alpha = 0.36 + flicker * 0.3 + light * 0.3
          break
        case 'paper':
          alpha = 0.05 + flicker * 0.07 + light * 0.14
          break
        case 'edge':
          color = accent
          alpha = 0.7 + flicker * 0.3
          break
        case 'screen':
          color = accent
          alpha = (0.2 + flicker * 0.18 + light * 0.25) * (0.75 + palette.glow * 1.5)
          break
        default:
          color = text
          alpha = 0.85 + flicker * 0.15
      }

      context.fillStyle = `rgba(${color},${Math.min(alpha, 1)})`
      context.fillText(char, (cell.col + 0.5) * cw, (cell.row + 0.5) * ch)
    }
  }

  let frame = 0
  let running = false
  let start = 0
  let offset = 0
  let last = 0

  // At most 12 frames a second: the art moves slowly, and fewer frames cost less.
  const loop = (now: number) => {
    if (!running) return
    if (!start) start = now - offset * 1000
    if (now - last >= 1000 / 12) {
      last = now
      draw((now - start) / 1000)
    }
    frame = requestAnimationFrame(loop)
  }

  layout()

  return {
    draw,
    play() {
      if (running) return
      running = true
      start = 0
      frame = requestAnimationFrame(loop)
    },
    pause(now = performance.now()) {
      if (!running) return
      running = false
      offset = start ? (now - start) / 1000 : offset
      cancelAnimationFrame(frame)
    },
    resize(t: number) {
      layout()
      if (!running) draw(t)
    },
    repaint(t: number) {
      palette = readPalette()
      if (!running) draw(t)
    },
    get time() {
      return offset
    },
  }
}
