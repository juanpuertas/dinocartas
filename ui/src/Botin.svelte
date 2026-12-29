<script>
  import { lista } from './granja.svelte.js'
  let { botin } = $props()
</script>

<span class="botin">{#each lista(botin) as [icono, n, que]}<span title={que}>{@html icono}<b>{n}</b></span>{/each}</span>

<style>
  .botin { display: inline-flex; flex-wrap: wrap; gap: .2rem .6rem; align-items: center; }
  .botin > span { display: inline-flex; align-items: center; gap: .15rem; } .botin :global(.icono) { width: 1.6rem; }
</style>
