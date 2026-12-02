/**
 * The closing artwork: an envelope with a shield over its corner, drawn in characters. The
 * envelope is written in disposable domain names, the shield in the word "blocked". The text
 * drifts along its shape and flickers softly. Like the hero scene, every frame is a pure
 * function of the time.
 */

export type ArtPalette = { muted: string; text: string; accent: string; glow: number }

const ENVELOPE = 'mailinator·yopmail·tempmail·guerrillamail·'
const SHIELD_WORD = 'blocked·'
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

type Kind = 'outline' | 'flap' | 'paper' | 'shield' | 'edge' | 'check'
type Cell = { col: number; row: number; kind: Kind; order: number }

const segmentDistance = (px: number, py: number, ax: number, ay: number, bx: number, by: number) => {
  const dx = bx - ax
  const dy = by - ay
  const t = Math.max(0, Math.min(1, ((px - ax) * dx + (py - ay) * dy) / (dx * dx + dy * dy)))
  return Math.hypot(px - (ax + t * dx), py - (ay + t * dy))
}

// The envelope, and the shield over its lower right corner.
const ENV = { x0: 0.03, y0: 0.12, x1: 0.98, y1: 0.8 }
const FLAP = { x: (ENV.x0 + ENV.x1) / 2, y: 0.47 }
const SHIELD = { x: 1.0, y: 0.6, w: 0.44, h: 0.62 }
const LINE = 0.024

/** Whether a point is inside the shield scaled by `s` around its centre. */
const inShield = (x: number, y: number, s: number) => {
  const w = SHIELD.w * s
  const h = SHIELD.h * s
  const nx = (x - SHIELD.x) / (w / 2)
  const ny = (y - (SHIELD.y - h / 2)) / h
  if (ny < 0.12 * nx * nx || ny > 1) return false
  const half = ny < 0.46 ? 1 : 1 - Math.pow((ny - 0.46) / 0.54, 1.7)
  return Math.abs(nx) <= half
}

const buildCells = () => {
  const cells: Cell[] = []
  for (let row = 0; row < ROWS; row++) {
    for (let col = 0; col < COLS; col++) {
      const x = ((col + 0.5) / COLS) * ASPECT
      const y = (row + 0.5) / ROWS
      if (inShield(x, y, 1)) {
        const check =
          segmentDistance(x, y, SHIELD.x - 0.085, SHIELD.y + 0.0, SHIELD.x - 0.02, SHIELD.y + 0.075) < LINE ||
          segmentDistance(x, y, SHIELD.x - 0.02, SHIELD.y + 0.075, SHIELD.x + 0.1, SHIELD.y - 0.08) < LINE
        cells.push({ col, row, kind: check ? 'check' : inShield(x, y, 0.86) ? 'shield' : 'edge', order: 0 })
        continue
      }
      // A clear ring around the shield separates it from the envelope behind.
      if (inShield(x, y, 1.14)) continue
      const inside = x >= ENV.x0 && x <= ENV.x1 && y >= ENV.y0 && y <= ENV.y1
      if (!inside) continue
      const edge = Math.min(x - ENV.x0, ENV.x1 - x, y - ENV.y0, ENV.y1 - y)
      if (edge < LINE) {
        cells.push({ col, row, kind: 'outline', order: 0 })
        continue
      }
      const flap =
        segmentDistance(x, y, ENV.x0, ENV.y0, FLAP.x, FLAP.y) < LINE * 0.9 ||
        segmentDistance(x, y, ENV.x1, ENV.y0, FLAP.x, FLAP.y) < LINE * 0.9
      cells.push({ col, row, kind: flap ? 'flap' : 'paper', order: 0 })
    }
  }
  let envelopeOrder = 0
  let shieldOrder = 0
  for (const cell of cells) {
    const shield = cell.kind === 'shield' || cell.kind === 'edge' || cell.kind === 'check'
    cell.order = shield ? shieldOrder++ : envelopeOrder++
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
    const envelopeShift = Math.floor(t * 2.2)
    const shieldShift = Math.floor(t * 1.4)
    const sweep = ((t * 9) % (COLS + 40)) - 30
    const slow = Math.floor(t * 3)
    const blend = t * 3 - slow
    const glitchFrame = Math.floor(t * 12)

    for (let index = 0; index < cells.length; index++) {
      const cell = cells[index]
      const shield = cell.kind === 'shield' || cell.kind === 'edge' || cell.kind === 'check'
      const stream = shield ? SHIELD_WORD : ENVELOPE
      let char = stream[(cell.order + (shield ? shieldShift : envelopeShift)) % stream.length]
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
        case 'flap':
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
        case 'shield':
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
