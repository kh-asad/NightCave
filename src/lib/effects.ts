import type { Rgb, Slot } from './bridge'
import { COLS, KEYS, ROWS } from './keys'

export const EFFECTS: { id: number; name: string; speed: boolean; color: boolean }[] = [
  { id: 1, name: 'Static', speed: false, color: true },
  { id: 2, name: 'Breathing', speed: true, color: true },
  { id: 3, name: 'Spectrum', speed: true, color: false },
  { id: 6, name: 'Wave', speed: true, color: true },
  { id: 13, name: 'Centre wave', speed: true, color: true },
  { id: 15, name: 'Rainbow wheel', speed: true, color: false },
  { id: 16, name: 'Waterfall', speed: true, color: false },
  { id: 11, name: 'Stream', speed: true, color: true },
  { id: 10, name: 'Snake', speed: true, color: true },
  { id: 5, name: 'Raindrops', speed: true, color: true },
  { id: 8, name: 'Twinkle', speed: true, color: true },
  { id: 12, name: 'Reactive', speed: true, color: true },
  { id: 7, name: 'Ripple', speed: true, color: true },
  { id: 4, name: 'Row ripple', speed: true, color: true },
  { id: 17, name: 'Centre flash', speed: true, color: true },
  { id: 32, name: 'Key by key', speed: false, color: false },
]
export const PER_KEY = 32

export const PALETTE: { name: string; rgb: Rgb }[] = [
  { name: 'Red', rgb: [255, 0, 0] },
  { name: 'Green', rgb: [0, 255, 0] },
  { name: 'Blue', rgb: [0, 0, 255] },
  { name: 'Yellow', rgb: [255, 255, 0] },
  { name: 'Magenta', rgb: [255, 0, 255] },
  { name: 'Cyan', rgb: [0, 255, 255] },
  { name: 'White', rgb: [255, 255, 255] },
]
/** The last palette place holds the colour of your own choosing. */
export const OWN = 6
export const MULTI = 7

const hue = (h: number): Rgb => {
  const f = (n: number) => {
    const k = (n + (((h % 1) + 1) % 1) * 6) % 6
    return 255 * (1 - Math.max(0, Math.min(k, 4 - k, 1)))
  }
  return [f(5), f(3), f(1)]
}
const noise = (n: number) => {
  const x = Math.sin(n * 127.1) * 43758.5453
  return x - Math.floor(x)
}
interface Point { x: number; y: number; row: number; index: number }
const at: Point[] = KEYS.map((k) => ({ x: (k.x + k.w / 2) / COLS, y: (k.y + 2) / ROWS, row: k.y, index: k.index }))

/** A likeness of what the keyboard shows at `t` seconds: one light per entry in KEYS. */
export function preview(effect: number, slot: Slot, colors: Rgb[], t: number, palette?: Rgb[], points = at): Rgb[] {
  const power = slot.brightness / 9
  const s = t * (0.35 + slot.speed * 0.3)
  const beat = Math.floor(s * 1.1)
  const since = s * 1.1 - beat
  const hit = points[Math.floor(noise(beat + 1) * points.length)]
  const bump = (d: number, w: number) => Math.max(0, 1 - Math.abs(d) / w)

  return points.map((p, i) => {
    const dx = (p.x - 0.5) * 2.6
    const dy = p.y - 0.5
    let shade = slot.color === MULTI ? hue(p.x) : palette?.[slot.color] ?? PALETTE[slot.color]?.rgb ?? PALETTE[0].rgb
    let level = 1
    const reach = Math.hypot((p.x - hit.x) * 2.6, p.y - hit.y)
    switch (effect) {
      case 2: level = 0.5 - 0.5 * Math.cos(s * 2.4); break
      case 3: shade = hue(s * 0.2); break
      case 4: level = p.row === hit.row ? bump(Math.abs(p.x - hit.x) * 2.6 - since * 2.8, 0.3) : 0; break
      case 5: case 8: {
        const phase = s * (0.5 + noise(i) * 0.4) + noise(i + 99) * 9
        level = noise(Math.floor(phase) * 31 + i) > 0.72 ? Math.sin((phase % 1) * Math.PI) : 0
        break
      }
      case 6: level = 0.5 + 0.5 * Math.cos((p.x * 1.6 - s * 0.6) * 2 * Math.PI); break
      case 7: level = bump(reach - since * 2.6, 0.28); break
      case 10: {
        const n = points.length
        level = Math.max(0, 1 - (((s * 14 - i) % n) + n) % n / 9)
        break
      }
      case 11: level = bump((((p.x * 1.3 + dy * 0.5 - s * 0.6) % 1) + 1) % 1 - 0.5, 0.4); break
      case 12: level = p === hit ? 1 - since : 0; break
      case 13: level = 0.5 + 0.5 * Math.cos((Math.abs(dx) * 0.8 - s * 0.6) * 2 * Math.PI); break
      case 15: shade = hue(Math.atan2(dy, dx) / (2 * Math.PI) + s * 0.2); break
      case 16: shade = hue(p.y * 0.8 - s * 0.3); break
      case 17: level = bump(Math.hypot(dx, dy) - since * 1.8, 0.4); break
      case 32: shade = colors[p.index] ?? [0, 0, 0]; break
    }
    const v = level * power
    return [shade[0] * v, shade[1] * v, shade[2] * v]
  })
}

// a board of 6 by 3, for the list of effects
const small: Point[] = Array.from({ length: 18 }, (_, i) => {
  const row = Math.floor(i / 6)
  return { x: ((i % 6) + 0.5) / 6, y: (row + 0.5) / 3, row, index: i }
})
const sampler = small.map((p) => PALETTE[(p.index * 5) % 7].rgb)
// the moment that shows each one best
const MOMENT: Record<number, number> = { 2: 0.9, 4: 1.15, 5: 2.3, 7: 1.1, 8: 3.4, 10: 0.62, 12: 1.02, 17: 1.15 }

/** An effect in miniature, in the colour it's set to. */
export function icon(effect: number, slot: Slot | undefined, palette?: Rgb[]): Rgb[] {
  const tints = palette?.some((c) => c.some(Boolean)) ? palette : undefined
  return preview(effect, { brightness: 9, speed: 2, color: slot?.color ?? MULTI }, sampler, MOMENT[effect] ?? 0.8, tints, small)
}

export const moves = (effect: number) => effect !== 1 && effect !== PER_KEY
