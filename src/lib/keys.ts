/** AULA F75: [matrix index, legend, width in quarter keys]; a bare number is a gap. */
type Cell = [number, string, number?] | number
const rows: Cell[][] = [
  [[0, 'Esc'], 4, [12, 'F1'], [18, 'F2'], [24, 'F3'], [30, 'F4'], 1.3, [36, 'F5'], [42, 'F6'], [48, 'F7'], [54, 'F8'], 1.3, [60, 'F9'], [66, 'F10'], [72, 'F11'], [78, 'F12']],
  [[1, '`'], [7, '1'], [13, '2'], [19, '3'], [25, '4'], [31, '5'], [37, '6'], [43, '7'], [49, '8'], [55, '9'], [61, '0'], [67, '-'], [73, '='], [79, 'Backspace', 8], [85, 'Delete']],
  [[2, 'Tab', 6], [8, 'Q'], [14, 'W'], [20, 'E'], [26, 'R'], [32, 'T'], [38, 'Y'], [44, 'U'], [50, 'I'], [56, 'O'], [62, 'P'], [68, '['], [74, ']'], [80, '\\', 6], [86, 'PgUp']],
  [[3, 'Caps Lock', 7], [9, 'A'], [15, 'S'], [21, 'D'], [27, 'F'], [33, 'G'], [39, 'H'], [45, 'J'], [51, 'K'], [57, 'L'], [63, ';'], [69, "'"], [81, 'Enter', 9], [87, 'PgDn']],
  [[4, 'Shift', 9], [10, 'Z'], [16, 'X'], [22, 'C'], [28, 'V'], [34, 'B'], [40, 'N'], [46, 'M'], [52, ','], [58, '.'], [64, '/'], [70, 'Shift', 7], [82, '↑'], [88, 'End']],
  [[5, 'Ctrl', 5], [11, 'Win', 5], [17, 'Alt', 5], [35, '', 25], [53, 'Fn', 5], [59, 'Ctrl', 5], 2, [77, '←'], [83, '↓'], [89, '→']],
]

export interface Key {
  index: number
  label: string
  /** the second character on keys that have two */
  shifted?: string
  /** which of the keyboard's three keycap colours */
  tone: 'letter' | 'mod' | 'accent'
  /** in quarter keys from the top left */
  x: number
  y: number
  w: number
}

const SHIFTED: Record<string, string> = {
  '`': '~', 1: '!', 2: '@', 3: '#', 4: '$', 5: '%', 6: '^', 7: '&', 8: '*', 9: '(', 0: ')', '-': '_', '=': '+',
  '[': '{', ']': '}', '\\': '|', ';': ':', "'": '"', ',': '<', '.': '>', '/': '?',
}
const ACCENT = [0, 81, 35, 82, 77, 83, 89]
const MOD_F = [36, 42, 48, 54]
const tone = (index: number, label: string): Key['tone'] =>
  ACCENT.includes(index) ? 'accent' : MOD_F.includes(index) || (label.length > 1 && !/^F\d/.test(label)) ? 'mod' : 'letter'

export const KEYS: Key[] = rows.flatMap((row, r) => {
  let x = 0
  const out: Key[] = []
  for (const c of row) {
    if (typeof c === 'number') {
      x += c
      continue
    }
    const w = c[2] ?? 4
    out.push({ index: c[0], label: c[1], shifted: SHIFTED[c[1]], tone: tone(c[0], c[1]), x, y: r === 0 ? 0 : r * 4 + 1.6, w })
    x += w
  }
  return out
})
export const COLS = 64
export const ROWS = 25.6
