import { bridge, type KeyboardSettings, type KeyboardState, type Link, type MouseSettings, type MouseState, type Rgb } from './bridge'

let changes = 0
/** Changes made with the same stamp are undone together. */
export const stamp = () => ++changes

/**
 * A value that lives on a device. Changes show at once and are sent one at a time, newest
 * last; if the device turns one down, the control goes back to what the device really holds.
 */
class Remote<T> {
  shown = $state.raw<T | null>(null)
  error = $state<string | null>(null)
  /** Only to look at: nothing can be changed on this connection. */
  locked = false
  busy = $state(false)
  history = $state.raw<{ v: T; n: number }[]>([])
  private held: T | null = null
  private next: T | null = null

  constructor(private send: (v: T) => Promise<unknown>) {}

  /** The device reported its value. */
  heard(v: T | null) {
    this.held = v
    if (!this.busy) this.shown = v
  }

  lock(on: boolean) {
    this.locked = on
    if (on && this.history.length) this.history = []
  }

  set(v: T, n = stamp()) {
    if (this.locked || this.shown === null || JSON.stringify(v) === JSON.stringify(this.shown)) return
    this.history = [...this.history.slice(-30), { v: this.shown, n }]
    this.push(v)
  }

  /** When the latest change happened, to undo across several of these in order. */
  get latest() {
    return this.history[this.history.length - 1]?.n ?? 0
  }

  undo() {
    const back = this.history[this.history.length - 1]
    if (back === undefined) return
    this.history = this.history.slice(0, -1)
    this.push(back.v)
  }

  private push(v: T) {
    this.shown = v
    this.error = null
    this.next = v
    if (!this.busy) void this.drain()
  }

  private async drain() {
    this.busy = true
    while (this.next !== null) {
      const v = this.next
      this.next = null
      try {
        await this.send($state.snapshot(v) as T)
        this.held = v
      } catch (e) {
        if (this.next === null) {
          const said = (this.error = String(e))
          setTimeout(() => this.error === said && (this.error = null), 8000)
          this.shown = this.held
          this.history = []
        }
      }
    }
    this.busy = false
  }
}

class Devices {
  mouse = $state.raw<MouseState>({ link: 'searching', cable: false, bluetooth: false, battery: null, charging: false, settings: null })
  keyboard = $state.raw<KeyboardState>({ link: 'searching', cable: false, bluetooth: false, battery: null, charging: false, settings: null, colors: null, palettes: null })
  mouseSettings = new Remote<MouseSettings>((v) => bridge.mouseSet(v))
  lighting = new Remote<KeyboardSettings>((v) => bridge.keyboardSet(v))
  colors = new Remote<Rgb[]>((v) => bridge.keyboardColors(v))
  palettes = new Remote<Rgb[][]>((v) => bridge.keyboardPalettes(v))
  mouseReading = $state(false)
  /** Whether each one is there. Moving from one connection to another takes a moment, so leaving waits. */
  here = $state({ mouse: false, keyboard: false })
  private leaving: Record<string, ReturnType<typeof setTimeout>> = {}
  mouseReadError = $state<string | null>(null)

  constructor() {
    const mouse = (s: MouseState) => {
      this.mouse = s
      this.notice('mouse', s.link)
      this.mouseSettings.heard(s.settings)
    }
    const keyboard = (s: KeyboardState) => {
      this.keyboard = s
      this.notice('keyboard', s.link)
      for (const r of [this.lighting, this.colors, this.palettes]) r.lock(s.bluetooth)
      this.lighting.heard(s.settings)
      this.colors.heard(s.colors)
      this.palettes.heard(s.palettes)
    }
    bridge.onMouse(mouse)
    bridge.onKeyboard(keyboard)
    void bridge.snapshot().then((s) => {
      mouse(s.mouse)
      keyboard(s.keyboard)
    })
  }

  private notice(which: 'mouse' | 'keyboard', link: Link) {
    if (link === 'searching') return // no news
    clearTimeout(this.leaving[which])
    if (link !== 'absent') this.here[which] = true
    else this.leaving[which] = setTimeout(() => (this.here[which] = false), 3000)
  }

  /** Asks the mouse for its settings, once. Everything after that comes from changes. */
  async readMouse() {
    if (this.mouse.bluetooth || this.mouseSettings.shown || this.mouseReading) return
    this.mouseReading = true
    this.mouseReadError = null
    try {
      await bridge.mouseLoad()
    } catch (e) {
      this.mouseReadError = String(e)
    }
    this.mouseReading = false
  }
}

export const devices = new Devices()
