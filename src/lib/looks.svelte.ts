// The colours both devices are sold in. These only change the drawings; the devices can't say
// which one they are.

interface Keycap { face: string; text: string }
export interface KeyboardLook {
  id: string
  name: string
  /** from top to bottom */
  body: [string, string]
  edge: string
  /** how bright the line around the case is */
  lip: number
  knob: string
  letter: Keycap
  mod: Keycap
  accent: Keycap
}
export const KEYBOARDS: KeyboardLook[] = [
  {
    id: 'navy', name: 'White and navy', body: ['#eceae7', '#d8d6d2'], edge: '#a3a29e', lip: 0.55, knob: '#e3e1dd',
    letter: { face: '#dfe0dd', text: '#1b1d23' }, mod: { face: '#b9c8d4', text: '#1b1d23' }, accent: { face: '#1c1f2d', text: '#f3f3f1' },
  },
  {
    id: 'blue', name: 'White and blue', body: ['#dfeaf2', '#c3d6e4'], edge: '#8fa9bd', lip: 0.6, knob: '#e8eef2',
    letter: { face: '#e4e7e9', text: '#33476b' }, mod: { face: '#aecbe6', text: '#33476b' }, accent: { face: '#6288bf', text: '#f5f8fb' },
  },
  {
    id: 'green', name: 'Green and lilac', body: ['#e0d9d6', '#cbc2c0'], edge: '#998f8e', lip: 0.45, knob: '#e6e1de',
    letter: { face: '#e6ddd1', text: '#3b3d4a' }, mod: { face: '#8f94b4', text: '#f5f1ea' }, accent: { face: '#56816b', text: '#f5f1ea' },
  },
  {
    id: 'black', name: 'Black and yellow', body: ['#26272a', '#191a1c'], edge: '#0b0b0c', lip: 0.1, knob: '#1c1d1f',
    letter: { face: '#2b2e3d', text: '#e2a656' }, mod: { face: '#1b1c1f', text: '#e2a656' }, accent: { face: '#e9a42b', text: '#201a10' },
  },
]

export interface MouseLook {
  id: string
  name: string
  /** from front to back */
  body: [string, string, string, string]
  /** the edges, and the light on its back */
  shade: string
  shine: number
  seam: string
  gap: string
  /** side buttons and DPI button */
  small: string
}
export const MICE: MouseLook[] = [
  { id: 'white', name: 'White', body: ['#f6f6f6', '#ebebeb', '#d3d4d5', '#b9babc'], shade: '#5a6068', shine: 0.6, seam: '#55585c', gap: '#d3d4d4', small: '#f0f1f1' },
  { id: 'black', name: 'Black', body: ['#3b3c3f', '#323336', '#28292b', '#1e1f21'], shade: '#000000', shine: 0.12, seam: '#0d0d0e', gap: '#222325', small: '#2b2c2f' },
  { id: 'red', name: 'Red', body: ['#ee4452', '#e63b49', '#d02f3d', '#b02431'], shade: '#4a0610', shine: 0.2, seam: '#6d131c', gap: '#c22c39', small: '#222326' },
]

/** A colour moved towards white (above 0) or black (below). */
function shift(hex: string, by: number): string {
  const to = by > 0 ? 255 : 0
  return '#' + [1, 3, 5].map((i) => {
    const v = parseInt(hex.slice(i, i + 2), 16)
    return Math.round(v + (to - v) * Math.abs(by)).toString(16).padStart(2, '0')
  }).join('')
}
/** A keycap's sides. On dark ones the front catches light, on light ones it's in shade. */
export function sides(face: string) {
  const dark = [1, 3, 5].every((i) => parseInt(face.slice(i, i + 2), 16) < 80)
  return { cap: shift(face, dark ? 0.07 : -0.06), right: shift(face, dark ? -0.3 : -0.24), front: shift(face, dark ? 0.13 : -0.13) }
}

const stored = (key: string, all: { id: string }[]) => Math.max(0, all.findIndex((x) => x.id === localStorage.getItem(key)))
let keyboard = $state(stored('keyboardLook', KEYBOARDS))
let mouse = $state(stored('mouseLook', MICE))

export const looks = {
  get keyboard() { return keyboard },
  set keyboard(i: number) {
    keyboard = i
    localStorage.setItem('keyboardLook', KEYBOARDS[i].id)
  },
  get mouse() { return mouse },
  set mouse(i: number) {
    mouse = i
    localStorage.setItem('mouseLook', MICE[i].id)
  },
}
