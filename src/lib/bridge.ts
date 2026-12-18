import { invoke, isTauri } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'

export type Rgb = [number, number, number]
export type Link = 'searching' | 'ready' | 'asleep' | 'absent'

export interface MouseSettings {
  stages: number[]
  active: number
  polling: number
  /** half minutes */
  sleep: number
  debounce: number
  angleSnap: boolean
  ripple: boolean
  buttons: number[]
  stageLights: Rgb[]
}
export interface MouseState {
  link: Link
  cable: boolean
  bluetooth: boolean
  battery: number | null
  charging: boolean
  settings: MouseSettings | null
}
export interface Slot {
  brightness: number
  speed: number
  color: number
}
export interface KeyboardSettings {
  effect: number
  slots: Slot[]
  side: number
  /** half minutes, 0 = never */
  sleep: number
  winLock: boolean
  knob: number
}
export interface KeyboardState {
  link: Link
  cable: boolean
  bluetooth: boolean
  /** unknown on the cable */
  battery: number | null
  charging: boolean
  settings: KeyboardSettings | null
  colors: Rgb[] | null
  /** seven colours per effect, by effect number from 0 */
  palettes: Rgb[][] | null
}
export interface Snapshot {
  mouse: MouseState
  keyboard: KeyboardState
}

export interface Bridge {
  snapshot(): Promise<Snapshot>
  onMouse(f: (s: MouseState) => void): void
  onKeyboard(f: (s: KeyboardState) => void): void
  mouseLoad(): Promise<unknown>
  mouseSet(settings: MouseSettings): Promise<unknown>
  keyboardSet(settings: KeyboardSettings): Promise<unknown>
  keyboardColors(colors: Rgb[]): Promise<unknown>
  keyboardPalettes(palettes: Rgb[][]): Promise<unknown>
  /** the window's own theme; null follows Windows */
  setTheme(theme: 'light' | 'dark' | null): Promise<unknown>
}

const real: Bridge = {
  snapshot: () => invoke('snapshot'),
  onMouse: (f) => void listen<MouseState>('mouse', (e) => f(e.payload)),
  onKeyboard: (f) => void listen<KeyboardState>('keyboard', (e) => f(e.payload)),
  mouseLoad: () => invoke('mouse_load'),
  mouseSet: (settings) => invoke('mouse_set', { settings }),
  keyboardSet: (settings) => invoke('keyboard_set', { settings }),
  keyboardColors: (colors) => invoke('keyboard_colors', { colors }),
  keyboardPalettes: (palettes) => invoke('keyboard_palettes', { palettes }),
  setTheme: (theme) => invoke('set_theme', { theme }),
}

/** Pretend devices for designing in a plain browser. `?state=asleep|absent|fail|loading|
 * charging|full|cable|mouse|keyboard|plug|bluetooth` shows the rest. */
function simulated(): Bridge {
  const mode = new URLSearchParams(location.search).get('state')
  const wait = (ms: number) => new Promise((r) => setTimeout(r, ms))
  const stored: MouseSettings = {
    stages: [800, 1600, 2400, 3300, 5000, 18000], active: 1, polling: 1000, sleep: 1, debounce: 4,
    angleSnap: false, ripple: false, buttons: [2, 3, 4, 6, 5, 13],
    stageLights: [[255, 0, 0], [0, 255, 0], [0, 0, 255], [255, 255, 0], [0, 255, 255], [255, 0, 255], [255, 64, 0], [255, 255, 255]],
  }
  const link: Link = mode === 'asleep' || mode === 'absent' ? mode : mode === 'loading' ? 'searching' : 'ready'
  const plugged = mode === 'charging' || mode === 'full' || mode === 'cable'
  const level = (n: number) => (mode === 'absent' || mode === 'loading' || mode === 'cable' ? null : mode === 'full' ? 100 : n)
  const s: Snapshot = {
    mouse: { link: mode === 'keyboard' ? 'absent' : link, cable: plugged, bluetooth: mode === 'bluetooth', battery: level(80), charging: plugged, settings: null },
    keyboard: {
      link: mode === 'mouse' ? 'absent' : link, cable: plugged, bluetooth: mode === 'bluetooth', battery: level(65), charging: plugged,
      settings: link !== 'ready' ? null : {
        effect: 12, side: 0, sleep: 10, winLock: false, knob: 0,
        slots: Array.from({ length: 34 }, () => ({ brightness: 7, speed: 4, color: 0 })),
      },
      colors: link !== 'ready' ? null : Array.from({ length: 126 }, (_, i): Rgb => (i % 7 ? [0, 0, 0] : [255, 0, 0])),
      palettes: link !== 'ready' ? null : Array.from({ length: 23 }, (_, e): Rgb[] => [e === 12 ? [0, 255, 255] : [255, 0, 0], [0, 255, 0], [0, 0, 255], [255, 255, 0], [255, 0, 255], [0, 255, 255], [255, 255, 255]]),
    },
  }
  let tellMouse = (_: MouseState) => {}
  let tellKeyboard = (_: KeyboardState) => {}
  const work = async (f: () => void) => {
    await wait(700)
    if (mode === 'fail') throw "The device didn't answer. Wake it up, then try again."
    f()
    tellMouse(structuredClone(s.mouse))
    tellKeyboard(structuredClone(s.keyboard))
  }
  if (mode === 'charging') {
    setInterval(() => {
      s.keyboard.battery = Math.min(100, s.keyboard.battery! + 1)
      tellKeyboard(structuredClone(s.keyboard))
    }, 1500)
  }
  if (mode === 'plug') {
    // comes and goes, the way unplugging it does
    const on = structuredClone(s.keyboard)
    let there = true
    setInterval(() => {
      there = !there
      s.keyboard = there ? structuredClone(on) : { link: 'absent', cable: false, bluetooth: false, battery: null, charging: false, settings: null, colors: null, palettes: null }
      tellKeyboard(structuredClone(s.keyboard))
    }, 5000)
  }
  return {
    snapshot: async () => structuredClone(s),
    onMouse: (f) => void (tellMouse = f),
    onKeyboard: (f) => void (tellKeyboard = f),
    mouseLoad: () => work(() => (s.mouse.settings ??= stored)),
    mouseSet: (v) => work(() => (s.mouse.settings = v)),
    keyboardSet: (v) => work(() => (s.keyboard.settings = v)),
    keyboardColors: (c) => work(() => (s.keyboard.colors = c)),
    keyboardPalettes: (p) => work(() => (s.keyboard.palettes = p)),
    setTheme: async () => {},
  }
}

export const bridge = isTauri() ? real : simulated()
