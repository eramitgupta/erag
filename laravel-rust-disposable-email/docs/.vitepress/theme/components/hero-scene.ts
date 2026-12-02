/**
 * The landing page's hero scene: envelopes drift left to right through a copper shield. Real
 * addresses pass and continue in a soft green-tinted neutral; disposable ones stop at the shield,
 * flash copper and fade out. Every frame is a pure function of the time, so the loop can pause
 * off screen and reduced motion can show one still frame.
 */

export type Palette = {
  text: string
  muted: string
  line: string
  accent: string
  pass: string
  bg: string
  glow: number
}

type Envelope = { depth: number; lane: number; speed: number; phase: number; bob: number; seed: number }

const REAL = ['gmail.com', 'company.com', 'outlook.com', 'proton.me']
const DISPOSABLE = ['mailinator.com', 'yopmail.com', 'tempmail.com', 'guerrillamail.com']

// A small integer hash, so every envelope's lane, speed and domain are fixed and repeatable.
const hash = (a: number, b = 0) => {
  let x = (a * 374761393 + b * 668265263) | 0
  x = Math.imul(x ^ (x >>> 13), 1274126177)
  return ((x ^ (x >>> 16)) >>> 0) / 4294967296
}

const smoothstep = (edge0: number, edge1: number, x: number) => {
  const t = Math.min(Math.max((x - edge0) / (edge1 - edge0), 0), 1)
  return t * t * (3 - 2 * t)
}

const hexToRgb = (hex: string) => {
  const value = hex.trim().replace('#', '')
  const full = value.length === 3 ? value.split('').map((c) => c + c).join('') : value
  const number = parseInt(full, 16)
  return [(number >> 16) & 255, (number >> 8) & 255, number & 255]
}

const mix = (from: string, to: string, amount: number) => {
  const a = hexToRgb(from)
  const b = hexToRgb(to)
  return `rgb(${a.map((v, i) => Math.round(v + (b[i] - v) * amount)).join(',')})`
}

const rgba = (hex: string, alpha: number) => `rgba(${hexToRgb(hex).join(',')},${Math.max(0, Math.min(1, alpha))})`

export function createHeroScene(canvas: HTMLCanvasElement, readPalette: () => Palette) {
  const context = canvas.getContext('2d')
  let palette = readPalette()
  let width = 0
  let height = 0
  let scroll = 0
  let envelopes: Envelope[] = []

  const layout = () => {
    const ratio = Math.min(window.devicePixelRatio || 1, 2)
    width = canvas.clientWidth
    height = canvas.clientHeight
    canvas.width = Math.round(width * ratio)
    canvas.height = Math.round(height * ratio)
    context?.setTransform(ratio, 0, 0, ratio, 0, 0)
    const count = width < 640 ? 16 : width < 1000 ? 24 : 32
    envelopes = Array.from({ length: count }, (_, index) => {
      const depth = hash(index, 1)
      return {
        depth,
        // Nine lanes, evenly spaced with a little jitter, so envelopes don't bunch up.
        lane: (((index * 4) % 9) / 4 - 1) + (hash(index, 2) - 0.5) * 0.12,
        speed: 22 + depth * 30,
        phase: hash(index, 3) * 4000,
        bob: hash(index, 4) * Math.PI * 2,
        seed: index,
      }
    }).sort((a, b) => a.depth - b.depth)
  }

  const shieldPath = (cx: number, cy: number, w: number, h: number) => {
    if (!context) return
    const top = cy - h / 2
    context.beginPath()
    context.moveTo(cx, top)
    context.bezierCurveTo(cx + w * 0.22, top + h * 0.08, cx + w * 0.38, top + h * 0.1, cx + w / 2, top + h * 0.12)
    context.lineTo(cx + w / 2, top + h * 0.46)
    context.bezierCurveTo(cx + w / 2, top + h * 0.76, cx + w * 0.22, top + h * 0.92, cx, top + h)
    context.bezierCurveTo(cx - w * 0.22, top + h * 0.92, cx - w / 2, top + h * 0.76, cx - w / 2, top + h * 0.46)
    context.lineTo(cx - w / 2, top + h * 0.12)
    context.bezierCurveTo(cx - w * 0.38, top + h * 0.1, cx - w * 0.22, top + h * 0.08, cx, top)
    context.closePath()
  }

  const drawEnvelope = (x: number, y: number, scale: number, stroke: string, alpha: number) => {
    if (!context || alpha <= 0.01) return
    const w = 26 * scale
    const h = 17 * scale
    context.globalAlpha = alpha
    context.strokeStyle = stroke
    context.lineWidth = 1.2
    context.fillStyle = palette.bg
    context.beginPath()
    if (context.roundRect) context.roundRect(x - w / 2, y - h / 2, w, h, 2.5 * scale)
    else context.rect(x - w / 2, y - h / 2, w, h)
    context.fill()
    context.stroke()
    context.beginPath()
    context.moveTo(x - w / 2 + 1.5, y - h / 2 + 1.5)
    context.lineTo(x, y + h * 0.08)
    context.lineTo(x + w / 2 - 1.5, y - h / 2 + 1.5)
    context.stroke()
    context.globalAlpha = 1
  }

  const draw = (t: number) => {
    if (!context || !width) return
    const { muted, line, accent, pass, bg } = palette
    context.clearRect(0, 0, width, height)

    const compact = width < 640
    // A slow camera drift, and the scene lags a little behind the page as it scrolls.
    const driftX = Math.sin(t * 0.07) * 10
    const driftY = Math.sin(t * 0.11) * 3
    const parallax = Math.min(scroll, 700)
    const cx = width * (compact ? 0.62 : 0.58) + driftX * 0.4
    const cy = height * 0.5 + driftY + parallax * 0.06
    const shieldH = Math.min(height * 0.56, 170)
    const shieldW = shieldH * 0.8
    const spread = height * 0.36
    const reach = width * 0.34
    const margin = 90
    const track = width + margin * 2
    const hitX = cx - shieldW * 0.46
    const fade = 52

    // How far each lane sits from the centre line: lanes narrow into the shield and open after it.
    const funnel = (x: number) => 0.2 + 0.8 * smoothstep(0, reach, Math.abs(x - cx))

    // Field lines: thin dotted lanes that converge on the shield.
    context.lineWidth = 1
    context.setLineDash([1.5, 6])
    for (const lane of [-1, -0.55, -0.15, 0.25, 0.7, 1]) {
      context.strokeStyle = rgba(line, 0.9)
      context.beginPath()
      for (let x = -10; x <= width + 10; x += 12) {
        const y = cy + lane * spread * funnel(x) * 0.92
        if (x === -10) context.moveTo(x, y)
        else context.lineTo(x, y)
      }
      context.stroke()
    }
    context.setLineDash([])

    // The shield glows a little brighter for a moment each time it stops an address.
    let boost = 0
    const positions = envelopes.map((envelope) => {
      const travelled = t * envelope.speed + envelope.phase
      const cycle = Math.floor(travelled / track)
      const x = (travelled % track) - margin + driftX * (0.4 + envelope.depth)
      const disposable = hash(envelope.seed * 31 + cycle, 7) < 0.4
      const labelled = envelope.depth > 0.5 && hash(envelope.seed * 17 + cycle, 9) < 0.55
      const names = disposable ? DISPOSABLE : REAL
      const label = names[Math.floor(hash(envelope.seed * 13 + cycle, 11) * names.length)]
      if (disposable && x > hitX && x < hitX + fade) boost = Math.max(boost, 1 - (x - hitX) / fade)
      return { envelope, x, disposable, labelled, label }
    })

    const breathe = 0.85 + 0.15 * Math.sin(t * 1.4)
    const glowRadius = shieldH * 1.25
    const glow = context.createRadialGradient(cx, cy, 0, cx, cy, glowRadius)
    glow.addColorStop(0, rgba(accent, palette.glow * (breathe + boost * 0.6)))
    glow.addColorStop(0.45, rgba(accent, palette.glow * 0.35 * (breathe + boost * 0.4)))
    glow.addColorStop(1, rgba(accent, 0))
    context.fillStyle = glow
    context.fillRect(cx - glowRadius, cy - glowRadius, glowRadius * 2, glowRadius * 2)

    context.font = `${compact ? 9.5 : 10.5}px 'JetBrains Mono', ui-monospace, monospace`
    context.textAlign = 'center'

    for (const { envelope, x, disposable, labelled, label } of positions) {
      const scale = 0.7 + envelope.depth * 0.75
      const base = 0.36 + envelope.depth * 0.54
      const lag = parallax * (0.03 + envelope.depth * 0.08)
      let drawX = x
      let alpha = base
      let color: string = muted
      let ring = 0

      if (disposable) {
        if (x >= hitX + fade) continue
        if (x >= hitX) {
          const progress = (x - hitX) / fade
          drawX = hitX + (x - hitX) * 0.18
          color = mix(muted, accent, Math.min(progress * 4, 1))
          alpha = Math.min(1, base + 0.4) * (1 - smoothstep(0.25, 1, progress))
          ring = progress
        }
      } else if (x > cx - shieldW * 0.5) {
        // Through the shield and out the other side in the green-tinted neutral.
        color = mix(muted, pass, smoothstep(cx - shieldW * 0.2, cx + shieldW * 0.9, x))
      }

      const y = cy + envelope.lane * spread * funnel(drawX) + Math.sin(t * 0.9 + envelope.bob) * 2.2 + lag
      drawEnvelope(drawX, y, scale, color, alpha)

      if (ring > 0) {
        context.globalAlpha = (1 - ring) * 0.55
        context.strokeStyle = accent
        context.lineWidth = 1
        context.beginPath()
        context.arc(drawX, y, 10 + ring * 22, 0, Math.PI * 2)
        context.stroke()
        context.globalAlpha = 1
      }

      // Labels hide while their envelope is behind the shield.
      if (labelled && alpha > 0.05 && Math.abs(drawX - cx) > shieldW * 0.75) {
        context.globalAlpha = alpha * 0.95
        context.fillStyle = color
        context.fillText(label, drawX, y - 13 * scale - 5)
        context.globalAlpha = 1
      }
    }

    // The shield sits over the lanes, so addresses seem to pass through it.
    shieldPath(cx, cy, shieldW, shieldH)
    context.fillStyle = rgba(bg, 0.92)
    context.fill()
    context.lineWidth = 1.5
    context.strokeStyle = rgba(accent, 0.85 + boost * 0.15)
    context.stroke()
    shieldPath(cx, cy + shieldH * 0.02, shieldW * 0.78, shieldH * 0.78)
    context.lineWidth = 1
    context.strokeStyle = rgba(accent, 0.3 + boost * 0.3)
    context.stroke()
    context.lineWidth = 1.6
    context.lineCap = 'round'
    context.lineJoin = 'round'
    context.strokeStyle = rgba(accent, 0.9)
    context.beginPath()
    context.moveTo(cx - shieldW * 0.16, cy + shieldH * 0.02)
    context.lineTo(cx - shieldW * 0.03, cy + shieldH * 0.13)
    context.lineTo(cx + shieldW * 0.18, cy - shieldH * 0.1)
    context.stroke()
    context.lineCap = 'butt'
  }

  let frame = 0
  let running = false
  let start = 0
  let offset = 0

  const loop = (now: number) => {
    if (!running) return
    if (!start) start = now - offset * 1000
    draw((now - start) / 1000)
    frame = requestAnimationFrame(loop)
  }

  layout()

  return {
    /** Draws the frame at `t` seconds. */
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
    setScroll(value: number) {
      scroll = value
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
