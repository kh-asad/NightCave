<script lang="ts">
  // For anything that has to wait. It appears only once the wait is noticeable, and after a
  // while says what might be holding things up.
  let { text = '', note = '', slow = '', small = false }: { text?: string; note?: string; slow?: string; small?: boolean } = $props()

  let seen = $state(false)
  let late = $state(false)
  $effect(() => {
    const a = setTimeout(() => (seen = true), 200)
    const b = setTimeout(() => (late = true), 6000)
    return () => { clearTimeout(a); clearTimeout(b) }
  })
</script>

<div class="loader" class:small class:seen role="status">
  <span class="keys" aria-hidden="true">{#each { length: small ? 3 : 5 }, i}<i style:--i={i}></i>{/each}</span>
  {#if text}<span>{text}</span>{/if}
  {#if note || (late && slow)}<span class="note">{late && slow ? slow : note}</span>{/if}
</div>

<style>
  .loader { display: grid; justify-items: center; gap: 4px; text-align: center; opacity: 0; transition: opacity 200ms ease-out; }
  .seen { opacity: 1; }
  .keys { display: flex; gap: 4px; margin-bottom: 8px; }
  i { width: 13px; height: 13px; border-radius: 3.5px; background: var(--ink); opacity: 0.16; animation: press 1.2s ease-in-out infinite; animation-delay: calc(var(--i) * 120ms); }
  .small { display: inline-flex; align-items: center; gap: 8px; color: var(--ink2); }
  .small .keys { margin: 0; gap: 3px; }
  .small i { width: 7px; height: 7px; border-radius: 2px; }
  @keyframes press { 0%, 55%, 100% { opacity: 0.16; transform: none } 22% { opacity: 0.9; transform: translateY(1.5px) } }
  @keyframes dim { 0%, 55%, 100% { opacity: 0.2 } 22% { opacity: 0.7 } }
  @media (prefers-reduced-motion: reduce) { i { animation-name: dim; } }
</style>
