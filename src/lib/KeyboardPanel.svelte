<script lang="ts">
  import type { KeyboardSettings, Rgb, Slot } from './bridge'
  import ColorEditor from './ColorEditor.svelte'
  import { EFFECTS, MULTI, OWN, PALETTE, PER_KEY } from './effects'
  import Loader from './Loader.svelte'
  import { KEYBOARDS, looks } from './looks.svelte'
  import Segmented from './Segmented.svelte'
  import Select from './Select.svelte'
  import Slider from './Slider.svelte'
  import { devices, stamp } from './store.svelte'
  import Toggle from './Toggle.svelte'

  let { brush = $bindable(), trying = $bindable() }: { brush: Rgb; trying: Rgb | null } = $props()

  const s = $derived(devices.lighting.shown)
  const effect = $derived(EFFECTS.find((e) => e.id === s?.effect))
  const slot = $derived(s?.slots[s.effect - 1])
  const set = (p: Partial<KeyboardSettings>, n?: number) => s && devices.lighting.set({ ...s, ...p }, n)
  const setSlot = (p: Partial<Slot>) => s && set({ slots: s.slots.map((x, i) => (i === s.effect - 1 ? { ...x, ...p } : x)) })

  const css = (c: Rgb) => `rgb(${c.join(' ')})`
  const same = (a: Rgb, b: Rgb) => a.every((v, i) => v === b[i])
  const nameOf = (c: Rgb) => PALETTE.find((p) => same(p.rgb, c))?.name ?? '#' + c.map((v) => v.toString(16).padStart(2, '0')).join('').toUpperCase()

  // What the keyboard holds for an effect. If that's all black, the standard colours stand in,
  // and get stored when one is picked.
  const colorsOf = (p?: Rgb[]) => (p?.some((c) => c.some(Boolean)) ? p : PALETTE.map((x) => x.rgb))
  const palette = $derived(colorsOf(devices.palettes.shown?.[s?.effect ?? 0]))
  const mode = $derived(slot?.color === MULTI ? 'many' : slot?.color === OWN ? 'custom' : 'preset')
  const pick = (m: string) => (m === 'preset' ? preset(0) : setSlot({ color: m === 'many' ? MULTI : OWN }))

  // The preset places can hold other colours, left by AULA's software. The presets are the same
  // for every effect all the same, and one is stored when it's picked. One step to undo.
  const PRESETS = PALETTE.slice(0, OWN).map((p) => p.rgb)
  function preset(i: number) {
    const all = devices.palettes.shown
    if (!s || !all) return
    const n = stamp()
    if (!same(palette[i], PRESETS[i]) || !all[s.effect].some((c) => c.some(Boolean)))
      devices.palettes.set(all.map((p, e) => (e === s.effect ? palette.map((x, j) => (j === i ? PRESETS[i] : x)) : p)), n)
    set({ slots: s.slots.map((x, j) => (j === s.effect - 1 ? { ...x, color: i } : x)) }, n)
  }

  /** Stores a custom colour for the given effects and has them use it. One step to undo. */
  function keep(c: Rgb, effects: number[]) {
    trying = null
    const all = devices.palettes.shown
    if (!s || !all) return
    const n = stamp()
    devices.palettes.set(all.map((p, e) => (effects.includes(e) ? colorsOf(p).map((x, i) => (i === OWN ? c : x)) : p)), n)
    set({ slots: s.slots.map((x, i) => (effects.includes(i + 1) ? { ...x, color: OWN } : x)) }, n)
  }
  const tintable = EFFECTS.filter((e) => e.color).map((e) => e.id)
  const everywhere = $derived(tintable.every((e) => s?.slots[e - 1].color === OWN && same(colorsOf(devices.palettes.shown?.[e])[OWN], palette[OWN])))

  const PACE = ['Slowest', 'Slow', 'Medium', 'Fast', 'Fastest']
  const SLEEP = [2, 3, 4, 6, 8, 10, 20, 30, 40].map((v) => ({ value: v, text: v === 2 ? '1 minute' : `${v / 2} minutes` })).concat({ value: 0, text: 'Never' })
</script>

{#if s && slot}
  {#if devices.keyboard.bluetooth}
    <p class="look">Over Bluetooth you can only look. To change settings, use the cable or the 2.4 GHz receiver.</p>
  {/if}
  <div class:locked={devices.keyboard.bluetooth} inert={devices.keyboard.bluetooth}>
  <h2 class="group">{effect?.name ?? 'Light'}</h2>
  <Slider label="Brightness" value={slot.brightness} max={9} text={(v) => (v ? `${Math.round((v / 9) * 100)}%` : 'Off')} change={(brightness) => setSlot({ brightness })} />
  {#if effect?.speed}
    <Slider label="Speed" value={slot.speed} max={4} text={(v) => PACE[v]} change={(speed) => setSlot({ speed })} />
  {/if}

  {#if effect?.color}
    <div class="color">
      <span class="label">Colour</span>
      <Segmented label="Colour" options={[{ value: 'preset', text: 'Preset' }, { value: 'custom', text: 'Custom' }, { value: 'many', text: 'Rainbow' }]} value={mode} change={pick} />
      {#if mode === 'preset'}
        <div class="swatches" role="radiogroup" aria-label="Preset colour">
          {#each PRESETS as c, i (i)}
            <label style:--c={css(c)} title={nameOf(c)}><input type="radio" name="color" aria-label={nameOf(c)} checked={same(palette[slot.color], c)} onchange={() => preset(i)} /><i></i></label>
          {/each}
        </div>
      {:else if mode === 'custom'}
        <ColorEditor value={palette[OWN]} input={(c) => (trying = c)} change={(c) => keep(c, [s.effect])} />
        <button class="push" disabled={everywhere} onclick={() => keep(palette[OWN], tintable)}>{everywhere ? 'Used for every effect' : 'Use for every effect'}</button>
      {/if}
    </div>
  {:else if s.effect === PER_KEY}
    <div class="color">
      <p class="note">Pick a colour, then drag across the keys.</p>
      <div class="swatches" role="radiogroup" aria-label="Brush">
        {#each PALETTE as c (c.name)}
          <label style:--c={css(c.rgb)} title={c.name}><input type="radio" name="brush" aria-label={c.name} checked={same(brush, c.rgb)} onchange={() => (brush = c.rgb)} /><i></i></label>
        {/each}
        <label class="off" title="No light"><input type="radio" name="brush" aria-label="No light" checked={same(brush, [0, 0, 0])} onchange={() => (brush = [0, 0, 0])} /><i></i></label>
      </div>
      <ColorEditor value={brush} input={(c) => (brush = c)} change={(c) => (brush = c)} />
    </div>
  {:else}
    <p class="note always">This effect always shows the whole rainbow.</p>
  {/if}

  <div class="rest">
    <h2 class="group">Keyboard</h2>
    <Toggle label="Lock the Windows key" value={s.winLock} change={(winLock) => set({ winLock })} />
    <Select label="Sleep after" options={SLEEP} value={s.sleep} change={(sleep) => set({ sleep })} />
    <div class="pair"><span>Knob</span>
      <Segmented label="Knob" options={[{ value: 0, text: 'Volume' }, { value: 1, text: 'Lighting' }]} value={s.knob} change={(knob) => set({ knob })} /></div>
    <Select label="Light bar" options={[{ value: 0, text: 'Off' }, { value: 3, text: 'Steady' }, { value: 2, text: 'Breathing' }, { value: 1, text: 'Filling' }]} value={s.side} change={(side) => set({ side })} />
  </div>
  </div>
  <!-- only the drawing, so it works over Bluetooth too -->
  <div class="rest">
    <h2 class="group">Picture</h2>
    <Select label="Colour" options={KEYBOARDS.map((k, value) => ({ value, text: k.name }))} value={looks.keyboard} change={(i) => (looks.keyboard = i)} />
  </div>
{:else}
  <div class="empty">
    {#if devices.keyboard.link === 'absent'}<p>The keyboard was disconnected.</p>
    {:else if devices.keyboard.link === 'asleep'}<p>Press any key to wake the keyboard.</p>
    {:else}<Loader text="Reading settings" note={devices.keyboard.bluetooth ? 'Takes about 10 seconds over Bluetooth' : ''} slow="It waits while you type" />{/if}
  </div>
{/if}

<style>
  .look { margin-bottom: 16px; padding-bottom: 14px; border-bottom: 1px solid light-dark(rgb(0 0 0 / 0.12), rgb(255 255 255 / 0.12)); color: var(--ink2); }
  .locked { opacity: 0.5; }
  .color { display: grid; gap: 10px; margin-top: 6px; }
  .swatches { display: flex; justify-content: space-between; }
  .swatches label { position: relative; flex: none; width: 29px; height: 29px; padding: 3.5px; border-radius: 50%; transition: transform 120ms ease-out; }
  .swatches label:active { transform: scale(0.88); }
  .swatches i { display: block; height: 100%; border-radius: 50%; background: var(--c); box-shadow: inset 0 0 0 1px light-dark(rgb(0 0 0 / 0.2), rgb(255 255 255 / 0.2)); }
  .swatches label:has(:checked) { box-shadow: 0 0 0 2px var(--ink); }
  .swatches label:has(:focus-visible) { outline: 2px solid var(--focus); outline-offset: 4px; }
  .swatches input { position: absolute; inset: 0; margin: 0; opacity: 0; }
  .off i { background: linear-gradient(45deg, transparent 46%, var(--ink2) 46% 54%, transparent 54%); }
  .always { margin-top: 8px; }
  .rest { margin-top: 24px; }
  .pair { display: flex; align-items: center; justify-content: space-between; gap: 12px; min-height: 40px; }
  .pair :global(.seg) { width: 156px; }
  .empty { height: 100%; display: grid; place-content: center; text-align: center; color: var(--ink2); padding: 0 12px; }
</style>
