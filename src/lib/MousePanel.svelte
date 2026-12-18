<script lang="ts">
  import type { MouseSettings } from './bridge'
  import DpiTrack from './DpiTrack.svelte'
  import Loader from './Loader.svelte'
  import { looks, MICE } from './looks.svelte'
  import Segmented from './Segmented.svelte'
  import Select from './Select.svelte'
  import { devices } from './store.svelte'
  import Toggle from './Toggle.svelte'

  let { mouseX, height, scale, picked = $bindable() }: { mouseX: number; height: number; scale: number; picked: number | null } = $props()

  const s = $derived(devices.mouseSettings.shown)
  const set = (p: Partial<MouseSettings>) => s && devices.mouseSettings.set({ ...s, ...p })

  const ACTIONS: [number, string][] = [
    [2, 'Left click'], [3, 'Right click'], [4, 'Middle click'], [7, 'Double click'], [6, 'Forward'], [5, 'Back'],
    [13, 'Next DPI stage'], [14, 'DPI up'], [15, 'DPI down'], [24, 'Play or pause'], [23, 'Next track'], [22, 'Previous track'],
    [27, 'Volume up'], [28, 'Volume down'], [26, 'Mute'], [1, 'Nothing'],
  ]
  const actions = ACTIONS.map(([value, text]) => ({ value, text }))

  // Each button's label sits beside it, joined by a line. Points are millimetres on the mouse,
  // from its top left; the mouse is 63 by 118.
  const BUTTONS = [
    { name: 'Left button', x: 18, y: 22, side: -1, row: 0 },
    { name: 'Right button', x: 45, y: 22, side: 1, row: 0 },
    { name: 'Wheel', x: 31.3, y: 22, side: 1, row: 1 },
    { name: 'Front side button', x: 5, y: 45, side: -1, row: 1 },
    { name: 'Rear side button', x: 5.2, y: 64, side: -1, row: 2 },
    { name: 'DPI button', x: 31.3, y: 44, side: 1, row: 2 },
  ]
  const LABEL = 142
  const top = $derived(height * 0.5 + 12 - 59 * scale - 56)
  const left = $derived(mouseX - 31.5 * scale)
  const spots = $derived(BUTTONS.map((b) => {
    const edge = b.side < 0 ? left - 30 : left + 63 * scale + 30
    return { ...b, px: left + b.x * scale, py: top + b.y * scale, lx: edge, ly: top + 38 * scale + (b.row - 1) * Math.max(22 * scale, 74) }
  }))

  const minutes = (v: number) => (v === 1 ? '30 seconds' : v === 2 ? '1 minute' : `${v / 2} minutes`)
  const SLEEP = [1, 2, 4, 6, 10, 20, 30, 40, 60].map((value) => ({ value, text: minutes(value) }))
  const DEBOUNCE = [4, 6, 8, 10, 12, 16, 20, 30, 40, 50].map((value) => ({ value, text: `${value} ms` }))
</script>

{#if s}
  <svg class="lines" aria-hidden="true">
    {#each spots as b, i}
      <path class:lit={picked === i} d="M{b.lx} {b.ly}H{b.lx - b.side * 14}L{b.px} {b.py}" />
      <circle class:lit={picked === i} cx={b.px} cy={b.py} r="2.500" />
    {/each}
  </svg>
  {#each spots as b, i}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div
      class="spot" style:top="{b.ly}px" style:left="{b.side < 0 ? b.lx - LABEL : b.lx}px" style:width="{LABEL}px"
      onpointerenter={() => (picked = i)} onpointerleave={() => (picked = null)}
    >
      <span class="note">{b.name}</span>
      <Select hideLabel label={b.name} options={actions} value={s.buttons[i]} onfocus={() => (picked = i)} onblur={() => (picked = null)}
        change={(v) => set({ buttons: s.buttons.map((x, j) => (j === i ? v : x)) })} />
    </div>
  {/each}

  <div class="side" style:left="{left + 63 * scale + 30 + LABEL + 48}px">
    <h2 class="group">Sensitivity</h2>
    <DpiTrack stages={s.stages} active={s.active} lights={s.stageLights} change={(stages, active) => set({ stages, active })} />

    <div class="rest">
      <div>
        <h2 class="group">Polling rate</h2>
        <Segmented label="Polling rate" options={[125, 250, 500, 1000].map((value) => ({ value, text: value === 1000 ? '1000 Hz' : String(value) }))} value={s.polling} change={(polling) => set({ polling })} />
      </div>
      <div>
        <h2 class="group">Tracking</h2>
        <Toggle label="Angle snapping" note="Straightens nearly straight lines" value={s.angleSnap} change={(angleSnap) => set({ angleSnap })} />
        <Toggle label="Ripple control" note="Smooths jitter at high DPI, adds a little delay" value={s.ripple} change={(ripple) => set({ ripple })} />
      </div>
      <div>
        <h2 class="group">Mouse</h2>
        <Select label="Sleep after" options={SLEEP} value={s.sleep} change={(sleep) => set({ sleep })} />
        <Select label="Click debounce" options={DEBOUNCE} value={s.debounce} change={(debounce) => set({ debounce })} />
        <Select label="Colour in the picture" options={MICE.map((m, value) => ({ value, text: m.name }))} value={looks.mouse} change={(i) => (looks.mouse = i)} />
      </div>
    </div>
  </div>
{:else}
  <div class="side wait" style:left="{left + 63 * scale + 110}px">
    {#if devices.mouse.link === 'absent'}
      <p>The mouse was disconnected.</p>
    {:else if devices.mouse.bluetooth}
      <p>The mouse only shares its battery level over Bluetooth. To see or change its settings, use the cable or the 2.4 GHz receiver.</p>
    {:else if devices.mouseReading}
      <Loader text="Reading settings" note={devices.mouse.cable ? '' : 'The pointer may pause for a moment. This happens once.'} />
    {:else}
      <p>{devices.mouseReadError ?? 'Settings not read yet.'}</p>
      <button class="push" onclick={() => devices.readMouse()}>Read settings</button>
    {/if}
  </div>
{/if}

<style>
  .lines { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; overflow: visible; }
  /* these cross both the page and the white mouse */
  path { fill: none; stroke: #7f9d90; stroke-width: 1; }
  circle { fill: #4f8a72; stroke: #f7f2e4; }
  path.lit { stroke: #4f8a72; stroke-width: 2; }
  circle.lit { fill: #12382f; }
  .spot { position: absolute; transform: translateY(-32px); }
  .spot .note { display: block; margin-bottom: 3px; padding-left: 2px; }
  .side { position: absolute; top: 0; bottom: 0; right: 40px; max-width: 520px; display: flex; flex-direction: column; justify-content: center; overflow: hidden auto; padding: 8px; margin: 0 -8px; }
  .rest { display: grid; gap: 26px; margin-top: 30px; }
  .rest :global(.toggle) { min-height: 46px; }
  .wait { align-items: start; gap: 10px; }
</style>
