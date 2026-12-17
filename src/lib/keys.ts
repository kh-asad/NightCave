/** AULA F75: [matrix index, legend, width in quarter keys]; a bare number is a gap. */
type Cell = [number, string, number?] | number
const rows: Cell[][] = [
  [[0, 'Esc'], 1, [12, 'F1'], [18, 'F2'], [24, 'F3'], [30, 'F4'], 1, [36, 'F5'], [42, 'F6'], [48, 'F7'], [54, 'F8'], 1, [60, 'F9'], [66, 'F10'], [72, 'F11'], [78, 'F12']],
  [[1, '`'], [7, '1'], [13, '2'], [19, '3'], [25, '4'], [31, '5'], [37, '6'], [43, '7'], [49, '8'], [55, '9'], [61, '0'], [67, '-'], [73, '='], [79, 'Backspace', 8], 1, [85, 'Del']],
  [[2, 'Tab', 6], [8, 'Q'], [14, 'W'], [20, 'E'], [26, 'R'], [32, 'T'], [38, 'Y'], [44, 'U'], [50, 'I'], [56, 'O'], [62, 'P'], [68, '['], [74, ']'], [80, '\\', 6], 1, [86, 'PgUp']],
  [[3, 'Caps', 7], [9, 'A'], [15, 'S'], [21, 'D'], [27, 'F'], [33, 'G'], [39, 'H'], [45, 'J'], [51, 'K'], [57, 'L'], [63, ';'], [69, "'"], [81, 'Enter', 9], 1, [87, 'PgDn']],
  [[4, 'Shift', 9], [10, 'Z'], [16, 'X'], [22, 'C'], [28, 'V'], [34, 'B'], [40, 'N'], [46, 'M'], [52, ','], [58, '.'], [64, '/'], [70, 'Shift', 7], 1, [82, '↑'], [88, 'End']],
  [[5, 'Ctrl', 5], [11, 'Win', 5], [17, 'Alt', 5], [35, '', 25], [53, 'Alt'], [59, 'Fn'], 5, [77, '←'], [83, '↓'], [89, '→']],
]

export interface Key {
  index: number
  label: string
  /** in quarter keys from the top left */
  x: number
  y: number
  w: number
}

export const KEYS: Key[] = rows.flatMap((row, r) => {
  let x = 0
  const out: Key[] = []
  for (const c of row) {
    if (typeof c === 'number') {
      x += c
      continue
    }
    const w = c[2] ?? 4
    out.push({ index: c[0], label: c[1], x, y: r === 0 ? 0 : r * 4 + 1, w })
    x += w
  }
  return out
})
export const COLS = 65
export const ROWS = 25
