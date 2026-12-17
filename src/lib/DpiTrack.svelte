<script lang="ts">
  import type { Rgb } from './bridge'
  import { rubberband, Spring, Tracker } from './spring.svelte'

  let { stages, active, lights, change }: {
    stages: number[]; active: number; lights: Rgb[]; change: (stages: number[], active: number) => void
  } = $props()

  // Doubling the DPI is the same distance anywhere on the track, as it is to the hand.
  const MIN = 100, MAX = 18000, EDGE = 13
  const span = Math.log(MAX / MIN)
  const toPos = (v: number) => Math.log(Math.max(v, MIN) / MIN) / span
  const toDpi = (x: number) => MIN * Math.exp(Math.min(1, Math.max(0, x)) * span)
  const tidy = (v: number) => {
    const step = v < 1000 ? 50 : v < 5000 ? 100 : 500
    return Math.round(v / step) * step
  }
  const allowed = (v: number) => {
    const c = Math.min(MAX, Math.max(50, v || 50))
    return c > 10000 ? Math.round(c / 100) * 100 : Math.round(c / 50) * 50
  }

  let track: HTMLElement
  let width = $state(400)
  let held = $state<{ i: number; dpi: number } | null>(null)
  // svelte-ignore state_referenced_locally
  const pos = Array.from({ length: 8 }, (_, i) => new Spring(toPos(stages[i] ?? 800), 0.85, 0.32))
  const speed = new Tracker()
  let grab = 0
  let start = 0
  let moved = false

  $effect(() => stages.forEach((v, i) => { if (held?.i !== i) pos[i].to(toPos(v)) }))

  const dpiOf = (i: number) => (held?.i === i ? held.dpi : stages[i])
  const replace = (i: number, v: number) => stages.map((x, j) => (j === i ? v : x))

  function down(e: PointerEvent, i: number) {
    ;(e.currentTarget as HTMLElement).setPointerCapture(e.pointerId)
    grab = e.clientX - (track.getBoundingClientRect().left + EDGE + pos[i].value * (width - 2 * EDGE))
    start = e.clientX
    moved = false
    held = { i, dpi: stages[i] }
  }
  function move(e: PointerEvent) {
    if (!held) return
    if (!moved && Math.abs(e.clientX - start) < 4) return
    moved = true
    const w = width - 2 * EDGE
    const raw = e.clientX - grab - track.getBoundingClientRect().left - EDGE
    const over = raw < 0 ? raw : raw > w ? raw - w : 0
    const x = (raw - over + rubberband(over, 50)) / w
    pos[held.i].jump(x)
    speed.add(x)
    held.dpi = tidy(toDpi(x))
  }
  function up() {
    if (!held) return
    const { i, dpi } = held
    held = null
    if (!moved) return change(stages, i) // a click picks the stage
    pos[i].to(toPos(dpi), speed.velocity)
    change(replace(i, dpi), active)
  }
  function key(e: KeyboardEvent, i: number) {
    const step = { ArrowRight: 50, ArrowUp: 50, ArrowLeft: -50, ArrowDown: -50, PageUp: 500, PageDown: -500 }[e.key]
    if (e.key === 'Enter' || e.key === ' ') change(stages, i)
    else if (step) change(replace(i, allowed(stages[i] + (stages[i] + step > 10000 ? step * (Math.abs(step) === 50 ? 2 : 1) : step))), active)
    else return
    e.preventDefault()
  }
  function remove(i: number) {
    const next = stages.filter((_, j) => j !== i)
    change(next, Math.min(i < active ? active - 1 : active, next.length - 1))
  }
</script>

<div class="track" bind:this={track} bind:clientWidth={width}>
  <div class="rail"></div>
  {#each [100, 200, 400, 800, 1600, 3200, 6400, 12800] as v}
    <span class="tick" style:left="{EDGE + toPos(v) * (width - 2 * EDGE)}px">{v.toLocaleString('en-US')}</span>
  {/each}
  {#each stages as _, i}
    <div
      class="stage" class:active={i === active} class:held={held?.i === i}
      style:transform="translateX({pos[i].value * (width - 2 * EDGE)}px)"
      role="slider" tabindex="0" aria-label="Stage {i + 1}{i === active ? ', in use' : ''}" aria-valuemin="50" aria-valuemax={MAX} aria-valuenow={dpiOf(i)} aria-valuetext="{dpiOf(i)} DPI"
      onpointerdown={(e) => down(e, i)} onpointermove={move} onpointerup={up} onpointercancel={up} onkeydown={(e) => key(e, i)}
    ><i>{i + 1}</i></div>
  {/each}
</div>

<div class="list">
  {#each stages as _, i}
    <div class="item" class:active={i === active}>
      <button class="use" aria-pressed={i === active} aria-label="Use stage {i + 1}" onclick={() => change(stages, i)}>
        {i + 1}<b style:background="rgb({lights[i].join(' ')})"></b>
      </button>
      <input
        inputmode="numeric" aria-label="Stage {i + 1} DPI" value={dpiOf(i)}
        onfocus={(e) => e.currentTarget.select()}
        onkeydown={(e) => e.key === 'Enter' && e.currentTarget.blur()}
        onchange={(e) => {
          const v = allowed(parseInt(e.currentTarget.value.replace(/\D/g, ''), 10))
          e.currentTarget.value = String(v)
          change(replace(i, v), active)
        }}
      />
      {#if stages.length > 1}<button class="remove" aria-label="Remove stage {i + 1}" title="Remove" onclick={() => remove(i)}><svg width="9" height="9" viewBox="0 0 9 9"><path d="M1 1l7 7M8 1L1 8" /></svg></button>{/if}
    </div>
  {/each}
  {#if stages.length < 8}
    <button class="push add" onclick={() => change([...stages, [800, 1600, 400, 3200, 6400, 12800, 1200, 2400].find((v) => !stages.includes(v)) ?? 800], active)}>Add stage</button>
  {/if}
</div>

<style>
  .track { position: relative; height: 62px; touch-action: none; }
  .rail { position: absolute; top: 12px; inset-inline: 0; height: 4px; border-radius: 2px; background: var(--line); }
  .tick { position: absolute; top: 36px; transform: translateX(-50%); font-size: 11.500px; letter-spacing: 0.01em; color: var(--ink2); font-variant-numeric: tabular-nums; }
  .tick::before { content: ''; position: absolute; left: 50%; top: -9px; height: 5px; border-left: 1px solid var(--line-strong); }
  .stage { position: absolute; top: 1px; left: 0; width: 26px; height: 26px; border-radius: 50%; }
  .stage i { display: grid; place-items: center; height: 100%; border-radius: 50%; font: 600 12px/1 inherit; font-style: normal; font-size: 12px; font-weight: 600; background: var(--raise); color: var(--ink); box-shadow: 0 0 0 0.5px rgb(0 0 0 / 0.2), 0 1.500px 4px rgb(0 0 0 / 0.26); transition: transform 160ms ease-out; }
  .active { z-index: 1; }
  .stage.active i { background: var(--ink); color: var(--desk); }
  .held { z-index: 2; }
  .stage.held i { transform: scale(1.18); }
  .list { display: grid; grid-template-columns: repeat(4, 1fr); gap: 8px; margin-top: 12px; }
  .item { position: relative; display: flex; align-items: center; border-radius: 8px; background: var(--fill); }
  .item.active { box-shadow: inset 0 0 0 1.500px var(--ink); }
  .use { display: flex; align-items: center; gap: 6px; padding: 6px 4px 6px 10px; font-weight: 600; border-radius: 8px; }
  .use:active { opacity: 0.5; }
  .use b { width: 7px; height: 7px; border-radius: 50%; box-shadow: 0 0 0 0.5px rgb(0 0 0 / 0.35); }
  input { flex: 1; min-width: 0; width: 0; padding: 6px 10px 6px 2px; border: 0; background: none; color: inherit; font: inherit; text-align: right; font-variant-numeric: tabular-nums; user-select: text; cursor: text; border-radius: 8px; }
  .remove { position: absolute; top: -6px; right: -6px; display: grid; place-items: center; width: 18px; height: 18px; border-radius: 50%; background: var(--ink); opacity: 0; transition: opacity 120ms; }
  .remove path { stroke: var(--desk); stroke-width: 1.600; stroke-linecap: round; }
  .item:hover .remove, .remove:focus-visible { opacity: 1; }
  .add { padding: 6px 8px; }
</style>
