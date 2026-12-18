<script lang="ts">
  import icon from '../icon-small.svg'
  import Battery from './lib/Battery.svelte'
  import type { Link, Rgb } from './lib/bridge'
  import { moves, OWN, PER_KEY, preview } from './lib/effects'
  import Charge from './lib/Charge.svelte'
  import EffectsDrawer from './lib/EffectsDrawer.svelte'
  import Keyboard from './lib/Keyboard.svelte'
  import KeyboardPanel from './lib/KeyboardPanel.svelte'
  import Loader from './lib/Loader.svelte'
  import Mouse from './lib/Mouse.svelte'
  import MousePanel from './lib/MousePanel.svelte'
  import Segmented from './lib/Segmented.svelte'
  import { Spring } from './lib/spring.svelte'
  import { devices } from './lib/store.svelte'
  import { CHOICES, theme } from './lib/theme.svelte'

  type View = 'desk' | 'keyboard' | 'mouse'
  let view = $state<View>('desk')
  let W = $state(innerWidth)
  let H = $state(innerHeight)

  // ------------------------------------------------ where the two devices are
  // Both are drawn at the same scale: the F75 is 323 mm wide, the R1 63 by 118 mm.
  const KB = 684, KB_H = 297 // the keyboard drawing's own size
  const MM = KB / 323
  const M = 63 * MM, M_H = 118 * MM

  const TOP = 56, EDGE = 12, DRAWER = 206, RAIL = 50, SIDE = 292
  let drawer = $state((localStorage.getItem('effects') ?? (innerWidth >= 1180 ? 'open' : 'closed')) === 'open')
  // svelte-ignore state_referenced_locally
  const reach = new Spring(drawer ? DRAWER : RAIL)
  function toggleDrawer() {
    drawer = !drawer
    localStorage.setItem('effects', drawer ? 'open' : 'closed')
    reach.to(drawer ? DRAWER : RAIL)
  }

  interface Place { x: number; y: number; s: number; o: number }
  const here = $derived(devices.here)
  const places = $derived.by((): { kb: Place; mouse: Place } => {
    const gap = 76
    const s = Math.min((W * 0.8) / (KB + gap + M), 1.1)
    const left = (W - (KB + gap + M) * s) / 2
    const mid = H * 0.43
    const both = here.keyboard && here.mouse
    // a device that isn't there waits where it will appear, a little smaller
    const kb = { x: both || !here.keyboard ? left + (KB * s) / 2 : W / 2, y: mid, s: here.keyboard ? s : s * 0.94, o: here.keyboard ? 1 : 0 }
    const mouse = { x: both || !here.mouse ? left + (KB + gap + M / 2) * s : W / 2, y: mid, s: here.mouse ? s : s * 0.94, o: here.mouse ? 1 : 0 }
    if (view === 'keyboard') {
      // in the middle of what the drawer and the settings leave free
      const from = EDGE + (drawer ? DRAWER : RAIL), free = W - from - SIDE - EDGE
      const big = Math.min((free - 56) / KB, (H - 240) / KB_H, 1.5)
      return { kb: { x: from + free / 2, y: TOP + (H - TOP - EDGE) / 2, s: big, o: 1 }, mouse: { x: W + M, y: mid, s, o: 0 } }
    }
    if (view === 'mouse') {
      return { kb: { x: -KB * s * 0.6, y: mid, s, o: 0 }, mouse: { x: mouseX, y: H * 0.5 + 12, s: mouseBig, o: 1 } }
    }
    return { kb, mouse }
  })
  // labels on both sides of the mouse (172 each), then the controls (at least 384)
  const mouseBig = $derived(Math.min((H - 190) / M_H, (W - 40 - 2 * 172 - 48 - 384 - 40) / M, 1.95))
  const mouseX = $derived(40 + 172 + (M * mouseBig) / 2 + Math.max(0, (W - 1180) * 0.3))

  class Body {
    x: Spring; y: Spring; s: Spring; o: Spring
    constructor(p: Place) {
      this.x = new Spring(p.x); this.y = new Spring(p.y); this.s = new Spring(p.s); this.o = new Spring(p.o)
    }
    go(p: Place, snap: boolean) {
      for (const k of ['x', 'y', 's', 'o'] as const) snap ? this[k].jump(p[k]) : this[k].to(p[k])
    }
  }
  // svelte-ignore state_referenced_locally
  const kb = new Body(places.kb), mouse = new Body(places.mouse)
  let sized = `${innerWidth}x${innerHeight}`
  const was = { keyboard: false, mouse: false }
  $effect(() => {
    const size = `${W}x${H}`
    const resized = size !== sized // follow the window edge directly, spring for everything else
    sized = size
    for (const [id, body, place] of [['keyboard', kb, places.kb], ['mouse', mouse, places.mouse]] as const) {
      if (here[id] && !was[id]) { body.x.jump(place.x); body.y.jump(place.y) } // just arrived: appear in place
      was[id] = here[id]
    }
    kb.go(places.kb, resized)
    mouse.go(places.mouse, resized)
  })
  const put = (b: Body) => `translate(-50%, -50%) translate(${b.x.value}px, ${b.y.value}px) scale(${b.s.value})`

  // back to the desk once the device you're looking at is gone
  $effect(() => { if (view !== 'desk' && !here[view]) view = 'desk' })
  const waiting = $derived(devices.keyboard.link === 'searching' || devices.mouse.link === 'searching')

  function open(v: View) {
    view = v
    if (v === 'mouse') void devices.readMouse()
  }

  // ------------------------------------------------ the keyboard's lights
  let t = $state(0.8)
  const light = $derived(devices.lighting.shown)
  const slot = $derived(light?.slots[light.effect - 1] ?? { brightness: 0, speed: 0, color: 0 })
  // while the colour picker is open its colour shows here, and goes to the keyboard when it closes
  let trying = $state.raw<Rgb | null>(null)
  const tint = $derived.by(() => {
    const p = devices.palettes.shown?.[light?.effect ?? 0]
    return p && trying ? p.map((c, i) => (i === OWN ? trying! : c)) : p
  })
  const lights = $derived(preview(light?.effect ?? 1, slot, devices.colors.shown ?? [], t, tint))
  $effect(() => {
    if (view !== 'keyboard' || !light || !moves(light.effect) || matchMedia('(prefers-reduced-motion: reduce)').matches) return
    let id = 0, shown = 0
    const start = performance.now() - t * 1000
    const tick = (now: number) => {
      if (now - shown > 30) { t = (now - start) / 1000; shown = now }
      id = requestAnimationFrame(tick)
    }
    id = requestAnimationFrame(tick)
    return () => cancelAnimationFrame(id)
  })

  // ------------------------------------------------ the mouse's light
  // The app hears about the mouse's own DPI button too, once the settings have been read.
  let flash = $state.raw<{ color: string; n: number } | null>(null)
  let stage = -1, flashes = 0
  $effect(() => {
    const m = devices.mouseSettings.shown
    if (m && stage >= 0 && m.active !== stage) flash = { color: `rgb(${m.stageLights[m.active].join(' ')})`, n: ++flashes }
    stage = m?.active ?? -1
  })

  // colouring single keys: show every stroke at once, send when the hand rests
  let brush = $state<Rgb>([255, 0, 0])
  let stroke = $state.raw<Rgb[] | null>(null)
  let rest = 0
  function paint(index: number) {
    const base = stroke ?? devices.colors.shown
    if (!base) return
    stroke = base.map((c, i) => (i === index ? ([...brush] as Rgb) : c))
    clearTimeout(rest)
    rest = setTimeout(() => {
      if (stroke) devices.colors.set(stroke)
      stroke = null
    }, 700)
  }
  const painted = $derived(stroke && light?.effect === PER_KEY ? preview(PER_KEY, slot, stroke, 0) : lights)

  // ------------------------------------------------ words
  const STATUS: Record<Link, string> = { searching: 'Reading settings', absent: 'Not connected', asleep: 'Asleep', ready: '2.4 GHz' }
  let picked = $state<number | null>(null)
  const remotes = $derived(view === 'mouse' ? [devices.mouseSettings] : [devices.lighting, devices.colors, devices.palettes])
  const saving = $derived(remotes.some((r) => r.busy))
  const error = $derived(remotes.map((r) => r.error).find(Boolean) ?? null)
  const undoable = $derived(remotes.filter((r) => r.history.length))
  function undo() {
    const n = Math.max(...undoable.map((r) => r.latest))
    for (const r of undoable.filter((r) => r.latest === n)) r.undo()
  }
</script>

<svelte:window
  bind:innerWidth={W} bind:innerHeight={H}
  onkeydown={(e) => {
    if (e.key === 'Escape') view = 'desk'
    if (e.key === 'b' && e.ctrlKey && view === 'keyboard') toggleDrawer()
    if (e.key === 'z' && e.ctrlKey && view !== 'desk') undo()
  }}
/>

<main>
  <div class="device" style:width="{KB}px" style:transform={put(kb)} style:opacity={kb.o.value} inert={view !== 'keyboard'} class:quiet={devices.keyboard.battery === null && !devices.keyboard.charging}>
    <div class="cable" class:in={devices.keyboard.charging}><i></i></div>
    <div class="shadow"></div>
    <Keyboard lights={painted} bar={light?.side} moving={view === 'keyboard'} paint={view === 'keyboard' && light?.effect === PER_KEY && !devices.keyboard.bluetooth ? paint : undefined} />
  </div>
  <div class="device mouse" style:width="{M}px" style:transform={put(mouse)} style:opacity={mouse.o.value} inert class:quiet={devices.mouse.battery === null && !devices.mouse.charging}>
    <div class="cable" class:in={devices.mouse.charging}><i></i></div>
    <div class="shadow"></div>
    <Mouse {picked} {flash} />
  </div>

  <nav aria-label="Your devices" class:gone={view !== 'desk'} inert={view !== 'desk'}>
    {#each [
      { id: 'keyboard' as const, name: 'AULA F75', at: kb, w: KB, h: KB_H, d: devices.keyboard, approx: false },
      { id: 'mouse' as const, name: 'Attack Shark R1', at: mouse, w: M, h: M_H, d: devices.mouse, approx: true },
    ] as d (d.id)}
      {@const s = d.at.s.value}
      <button
        class="spot" inert={!here[d.id]} style:opacity={here[d.id] ? 1 : 0} onclick={() => open(d.id)}
        style:left="{d.at.x.value - Math.max((d.w * s) / 2 + 18, 130)}px" style:width="{Math.max(d.w * s + 36, 260)}px"
        style:top="{d.at.y.value - (KB_H * s) / 2 - 18}px" style:padding-top="{KB_H * s + 44}px"
      >
        <span class="name">{d.name}</span>
        {#if d.d.charging}
          <Charge percent={d.d.battery} name={d.name} />
        {:else}
          <Battery percent={d.d.battery} approx={d.approx} />
          <span class="status">{d.d.link === 'ready' && d.d.bluetooth ? 'Bluetooth' : STATUS[d.d.link]}</span>
        {/if}
      </button>
    {/each}
  </nav>

  {#if !here.keyboard && !here.mouse}
    <div class="brand"><img src={icon} width="26" height="26" alt="" />NightCave</div>
    {#if waiting}
      <div class="nobody"><Loader text="Looking for your devices" slow="Press a key or move the mouse to wake them" /></div>
    {:else}
      <div class="nobody" role="status">
        <svg width="34" height="470" viewBox="0 0 34 470" aria-hidden="true">
          <path class="lead" d="M17 0V400" /><rect class="plug" x="3" y="398" width="28" height="44" rx="6" /><path class="metal" d="M7 442h20v23a3 3 0 0 1-3 3H10a3 3 0 0 1-3-3Z" /><path class="holes" d="M12 452h3.500M18.500 452H22" />
        </svg>
        <h1>No devices connected</h1>
        <p>Plug in the 2.4 GHz receiver, or connect your keyboard or mouse by cable or Bluetooth.</p>
      </div>
    {/if}
  {/if}

  <!-- at the bottom, clear of the cables that come in from the top -->
  <div class="theme" class:gone={view !== 'desk'} inert={view !== 'desk'}>
    <Segmented label="Appearance" options={CHOICES} value={theme.choice} change={theme.set} />
  </div>

  {#if view !== 'desk'}
    <header>
      <button class="back" onclick={() => (view = 'desk')}>
        <svg width="8" height="13" viewBox="0 0 8 13" aria-hidden="true"><path d="M6.800 1.200L1.400 6.500l5.400 5.300" /></svg>Desk
      </button>
      <h1>{view === 'keyboard' ? 'AULA F75' : 'Attack Shark R1'}</h1>
      <div class="right">
        {#if saving}<Loader small text="Saving" slow={view === 'keyboard' ? 'It waits while you type' : 'Still waiting for the mouse'} />{/if}
        {#if undoable.length}<button class="push" onclick={undo}>Undo</button>{/if}
        <Battery size="small" percent={devices[view].battery} charging={devices[view].charging} approx={view === 'mouse'} />
      </div>
    </header>
  {/if}

  <section class="panel effects" class:on={view === 'keyboard'} inert={view !== 'keyboard'} style:width="{reach.value}px">
    <EffectsDrawer open={drawer} toggle={toggleDrawer} />
  </section>
  {#if view === 'keyboard' && devices.keyboard.charging}
    <div class="charging" style:left="{kb.x.value}px" style:top="{places.kb.y + (KB_H * places.kb.s) / 2 + 30}px">
      <Charge percent={devices.keyboard.battery} name="AULA F75" />
    </div>
  {:else if view === 'mouse' && devices.mouse.charging}
    <div class="charging" style:left="{mouse.x.value}px" style:bottom="14px">
      <Charge percent={devices.mouse.battery} name="Attack Shark R1" />
    </div>
  {/if}
  <section class="panel keys" class:on={view === 'keyboard'} inert={view !== 'keyboard'}>
    <KeyboardPanel bind:brush bind:trying />
  </section>
  <section class="panel hand" class:on={view === 'mouse'} inert={view !== 'mouse'}>
    <MousePanel {mouseX} height={H} scale={places.mouse.s * MM} bind:picked />
  </section>

  {#if error && view !== 'desk'}<p class="error" role="alert">{error}</p>{/if}
</main>

<style>
  main { position: fixed; inset: 0; overflow: hidden; }
  .device { position: absolute; left: 0; top: 0; transform-origin: center; transition: filter 300ms; }
  .quiet { filter: saturate(0) opacity(0.45); }
  .shadow { position: absolute; z-index: -1; pointer-events: none; inset: 5% 1.5% -3%; border-radius: 22px; background: var(--shadow); filter: blur(18px); }
  .mouse .shadow { border-radius: 45% 45% 50% 50%; inset: 5% 2% -4%; filter: blur(12px); }

  .theme { position: absolute; right: 16px; bottom: 16px; width: 204px; }
  nav, .theme { transition: opacity 220ms ease-out; }
  .gone { opacity: 0; transition-duration: 110ms; }
  .spot { position: absolute; display: grid; justify-items: center; padding-bottom: 20px; border-radius: 28px; transition: background 180ms ease-out, opacity 220ms ease-out; }
  .spot:hover { background: var(--fill); }
  .spot:active { background: var(--line); transition-duration: 0ms; }
  .name { font-size: 15px; font-weight: 600; letter-spacing: -0.006em; margin-bottom: 9px; }
  .status { color: var(--ink2); margin-top: 8px; }

  .brand { position: absolute; left: 20px; top: 15px; display: flex; align-items: center; gap: 10px; font-size: 15px; font-weight: 600; letter-spacing: -0.006em; animation: arrive 240ms ease-out; }
  /* the plug hangs to the middle of the window, whatever its height */
  .nobody { position: absolute; left: 50%; top: calc(50% - 12px); width: 360px; margin-left: -180px; text-align: center; animation: arrive 320ms ease-out; }
  .nobody svg { position: absolute; left: 50%; bottom: calc(100% + 30px); margin-left: -17px; animation: lower 620ms cubic-bezier(0.2, 0.8, 0.3, 1); }
  .nobody h1 { font-size: 22px; letter-spacing: -0.016em; margin-bottom: 6px; }
  .nobody p { color: var(--ink2); text-wrap: balance; }
  .lead { stroke: light-dark(#3a423e, #55635b); stroke-width: 6; }
  .plug { fill: light-dark(#262c29, #6a7a70); }
  .metal { fill: light-dark(#a9aca0, #b4b8a8); }
  .holes { stroke: light-dark(#4b524c, #2c3530); stroke-width: 4; }
  @keyframes lower { from { transform: translateY(-60px) } }

  header { position: absolute; inset: 0 0 auto; height: 56px; padding: 0 20px; display: flex; align-items: center; gap: 10px; animation: arrive 240ms ease-out; }
  /* on the left, so a cable coming in from the top never runs through it */
  h1 { font-size: 15px; font-weight: 600; letter-spacing: -0.006em; }
  .back { display: flex; align-items: center; gap: 8px; padding: 6px 12px 6px 8px; border-radius: 8px; transition: opacity 100ms; }
  .back:hover { background: var(--fill); }
  .back:active { opacity: 0.5; }
  .back path { fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .right { margin-left: auto; display: flex; align-items: center; gap: 14px; }
  @keyframes arrive { from { opacity: 0 } }

  .panel { position: absolute; opacity: 0; transition: opacity 120ms ease-out, transform 320ms cubic-bezier(0.2, 0.8, 0.3, 1); }
  .panel.on { opacity: 1; transform: none; transition: opacity 260ms ease-out 90ms, transform 420ms cubic-bezier(0.2, 0.8, 0.3, 1) 40ms; }
  .keys, .effects { top: 56px; bottom: 12px; border-radius: 16px; background: var(--side); }
  .keys { right: 12px; width: 292px; padding: 16px 18px; overflow: hidden auto; scrollbar-width: thin; scrollbar-color: var(--line-strong) transparent; transform: translateX(36px); }
  .effects { left: 12px; padding: 4px; display: flex; flex-direction: column; overflow: hidden; transform: translateX(-36px); }
  .charging { position: absolute; transform: translateX(-50%); animation: arrive 260ms ease-out; }
  /* the cable comes in from behind the desk and slides home */
  .cable { position: absolute; z-index: -1; left: 50%; bottom: calc(100% - 6px); width: 18px; height: 1400px; margin-left: -9px; opacity: 0; transform: translateY(-70px); transition: transform 420ms cubic-bezier(0.2, 0.8, 0.3, 1), opacity 200ms; }
  .cable.in { opacity: 1; transform: none; }
  .cable::before { content: ''; position: absolute; inset: 0 6px 20px; background: light-dark(#3a423e, #55635b); }
  .cable i { position: absolute; inset: auto 0 0; height: 26px; border-radius: 5px 5px 2px 2px; background: light-dark(#262c29, #6a7a70); }
  .hand { inset: 56px 0 0; transform: translateX(36px); }
  .error { position: absolute; left: 50%; bottom: 18px; transform: translateX(-50%); padding: 9px 16px; border-radius: 10px; background: var(--ink); color: var(--desk); animation: arrive 180ms ease-out; }
  @media (prefers-reduced-motion: reduce) { .panel, .cable { transform: none !important; } .nobody svg { animation: none; } }
</style>
