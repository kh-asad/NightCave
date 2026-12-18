// Makes every icon file from the two drawings: icon-small.svg up to 32 px, icon.svg above.
import { execSync } from 'node:child_process'
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'

const SMALL = [16, 20, 24, 32], LARGE = [48, 64, 128, 256, 512]
const out = 'src-tauri/icons'
const dir = mkdtempSync(join(tmpdir(), 'icons-'))
const png = {}
for (const [svg, sizes] of [['icon-small.svg', SMALL], ['icon.svg', LARGE]]) {
  execSync(`npx tauri icon ${svg} -o "${dir}" -p ${sizes.join(',')}`, { stdio: 'inherit' })
  for (const s of sizes) png[s] = readFileSync(join(dir, `${s}x${s}.png`))
}
rmSync(dir, { recursive: true })

for (const [name, s] of [['32x32', 32], ['64x64', 64], ['128x128', 128], ['128x128@2x', 256], ['icon', 512]]) {
  writeFileSync(`${out}/${name}.png`, png[s])
}

// an .ico is a list of sizes followed by the PNGs themselves
const sizes = [16, 20, 24, 32, 48, 64, 256]
const head = Buffer.alloc(6 + 16 * sizes.length)
head.writeUInt16LE(1, 2)
head.writeUInt16LE(sizes.length, 4)
let at = head.length
sizes.forEach((s, i) => {
  const e = 6 + 16 * i
  head[e] = head[e + 1] = s % 256 // 0 means 256
  head.writeUInt16LE(1, e + 4)
  head.writeUInt16LE(32, e + 6)
  head.writeUInt32LE(png[s].length, e + 8)
  head.writeUInt32LE(at, e + 12)
  at += png[s].length
})
writeFileSync(`${out}/icon.ico`, Buffer.concat([head, ...sizes.map((s) => png[s])]))
