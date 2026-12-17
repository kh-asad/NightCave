/**
 * Springs in Apple's terms: damping ratio (1 = no overshoot) and response in seconds.
 * A new target keeps the current position and speed, so any motion can be redirected midway.
 */
const moving = new Set<Spring>()
let last = 0

const still = matchMedia('(prefers-reduced-motion: reduce)')

function frame(now: number) {
  const dt = Math.min((now - last) / 1000, 1 / 20)
  last = now
  for (const s of moving) if (s.step(dt)) moving.delete(s)
  if (moving.size) requestAnimationFrame(frame)
}

export class Spring {
  value = $state(0)
  target = 0
  velocity = 0

  constructor(start: number, private damping = 1, private response = 0.42) {
    this.value = this.target = start
  }

  to(target: number, velocity?: number) {
    this.target = target
    if (velocity !== undefined) this.velocity = velocity
    if (still.matches) return this.jump(target)
    if (!moving.size) {
      last = performance.now()
      requestAnimationFrame(frame)
    }
    moving.add(this)
  }

  jump(to: number) {
    this.value = this.target = to
    this.velocity = 0
    moving.delete(this)
  }

  step(dt: number) {
    const w = (2 * Math.PI) / this.response
    const n = Math.ceil(dt * 240)
    const h = dt / n
    let x = this.value
    for (let i = 0; i < n; i++) {
      this.velocity += (-w * w * (x - this.target) - 2 * this.damping * w * this.velocity) * h
      x += this.velocity * h
    }
    const done = Math.abs(x - this.target) < 0.0005 && Math.abs(this.velocity) < 0.005
    this.value = done ? this.target : x
    if (done) this.velocity = 0
    return done
  }
}

/** Follow further past an edge ever less, instead of stopping dead. */
export const rubberband = (over: number, size: number) => (over * size * 0.55) / (size + 0.55 * Math.abs(over))

/** Pointer speed over the last few moves, in units per second. */
export class Tracker {
  private points: [number, number][] = []
  add(x: number) {
    const t = performance.now()
    this.points = [...this.points.filter((p) => t - p[0] < 80), [t, x]]
  }
  get velocity() {
    const a = this.points[0]
    const b = this.points[this.points.length - 1]
    return a && b && b[0] - a[0] > 8 ? ((b[1] - a[1]) / (b[0] - a[0])) * 1000 : 0
  }
}
