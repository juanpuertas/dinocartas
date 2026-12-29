<script>
  import { G, buscar, poder } from './granja.svelte.js'
  import { I } from './iconos.js'
  import Dino from './Dino.svelte'
  import Recursos from './Recursos.svelte'
  let { cat, equipo, ir, abrir } = $props()
  const g = $derived(G.e.granja)
  const listas = $derived(G.e.misiones.filter((m) => !m.cobrada && m.llevas >= m.meta).length)
  const recoger = $derived(G.e.puestos.filter((p) => p.listo && (p.elemento !== 'Aire' || g.huevos.some((h) => h.faltan))).length)
  const nacer = $derived(g.huevos.filter((h) => !h.faltan).length)
  const pase = $derived(G.e.nivel - 1 - g.pase)
  const lado = $derived([['pase', 'Pase de Temporada', pase], ['eventos', 'Eventos', 0], ['buzon', 'Buzón', g.buzon.length], ['trabajo', 'Trabajo', recoger]])
  const barra = $derived([['tienda', 'Tienda', 0], ['inventario', 'Inventario', 0], ['dinos', 'Dinos', 0], ['mazos', 'Mazos', 0], ['crianza', 'Crianza', nacer], ['tabla', 'Tabla', 0]])
  const HOJAS = ['pase', 'eventos', 'buzon', 'tienda', 'tabla']
  const pulsar = (x) => (HOJAS.includes(x) ? abrir(x) : ir(x))
</script>

{#snippet globo(n)}{#if n > 0}<em class="globo" aria-label="{n} por recoger">{n}</em>{/if}{/snippet}
{#snippet enredadera()}<svg class="liana" viewBox="0 0 90 90" aria-hidden="true"><path d="M8 20Q40 8 50 34T76 70Q80 84 68 82" fill="none" stroke="#3f7a3c" stroke-width="5" stroke-linecap="round" /><g fill="#79bb52" stroke="#2f5f32" stroke-width="2.4" stroke-linejoin="round"><path d="M22 14Q10-4 34 0Q40 10 22 14Z" /><path d="M34 14Q46-4 60 8Q54 22 34 14Z" /><path d="M50 32Q70 18 78 34Q66 46 50 32Z" /><path d="M54 44Q36 44 36 60Q52 64 54 44Z" /><path d="M70 60Q90 52 90 68Q80 76 70 60Z" /></g></svg>{/snippet}

<button class="perfil" title="Cambiar de nombre" onclick={() => abrir('ajustes')}>
  <span class="avatar"><span><Dino {...equipo[0]} /></span></span>
  <span class="chapa"><b>{g.jugador}</b><small>Nv. {G.e.nivel}<i title="{G.e.xp[0]} de {G.e.xp[1]} de experiencia"><u style="width:{(100 * G.e.xp[0]) / G.e.xp[1]}%"></u></i></small></span>
  <span class="ramo">{@render enredadera()}</span>
</button>
<div class="caudal"><Recursos tienda={() => abrir('tienda')} ajustes={() => abrir('ajustes')} /></div>

<div class="titulo-equipo">
  <span class="l1">{@render enredadera()}</span><span class="l2">{@render enredadera()}</span>
  <h1>Tu equipo</h1>
  <p title="Suma del ataque y el escudo de sus 12 cartas">Poder: {poder(cat, equipo).toLocaleString('es-ES')}</p>
</div>

<nav class="lado" aria-label="Novedades">{#each lado as [id, texto, n]}<button onclick={() => pulsar(id)}>{@html I(id)}<b>{texto}</b>{@render globo(n)}</button>{/each}</nav>

<nav class="barra" aria-label="Menú">
  {#each barra as [id, texto, n]}<button onclick={() => pulsar(id)}>{@html I(id)}<b>{texto}</b>{@render globo(n)}</button>{/each}
</nav>

<div class="jugar">
  <button class="placa verde" onclick={() => ir('aventura')}>{@html I('aventura')}<b>Aventura</b></button>
  <button class="placa naranja" onclick={() => ir('arena')}>{@html I('arena')}<b>Arena</b></button>
  <button class="nota" onclick={() => abrir('misiones')}>{@html I('misiones')}<b>Misiones<br />diarias</b>{@render globo(listas)}</button>
</div>

<style>
  .perfil, .caudal, .titulo-equipo, .lado, .barra, .jugar { position: absolute; z-index: 3; }
  .perfil, .lado button, .barra button { background: none; border: 0; box-shadow: none; padding: 0; }
  b { font-weight: 400; }
  .perfil { left: 1.5rem; top: 1.4rem; display: flex; align-items: center; }
  .avatar { width: 8rem; height: 8rem; border-radius: 50%; border: 9px solid #a89b8a; box-shadow: 0 0 0 3px var(--tinta), inset 0 0 0 3px var(--tinta), 0 6px 0 3px #0003; background: #4f8f94; overflow: hidden; z-index: 1; flex: none; }
  .avatar span { display: block; width: 11rem; margin: -1.45rem 0 0 -3.8rem; }
  .chapa { display: grid; gap: .1rem; text-align: left; margin-left: -1.4rem; padding: .6rem 1.8rem .7rem 2.3rem; min-width: 15rem; background: linear-gradient(#a99b89, #83776a); border: 3px solid var(--tinta); border-radius: 14px 26px 18px 14px; box-shadow: inset 0 0 0 3px #c3b7a4, 0 5px 0 #0003; font-size: 1.5rem; line-height: 1.15; }
  .chapa small { display: flex; align-items: center; gap: .6rem; font: 400 1.15rem var(--titular); color: #ffe08a; } .chapa i { flex: 1; height: 1.1rem; background: #4b3423; border: 2.5px solid var(--tinta); border-radius: 9px; overflow: hidden; } .chapa u { display: block; height: 100%; background: linear-gradient(#ffd45e, #f39a22); }
  .ramo { position: absolute; right: -1rem; top: -.4rem; width: 4rem; } .liana { width: 100%; display: block; overflow: visible; }
  .caudal { right: 1.5rem; top: 1.8rem; }
  .titulo-equipo { left: 50%; top: 9.2rem; transform: translateX(-50%); text-align: center; }
  h1 { font-size: 2.5rem; padding: .5rem 3rem .6rem; background: linear-gradient(#b3a694, #857969); border: 3.5px solid var(--tinta); border-radius: 18px 14px 20px 15px; box-shadow: inset 0 0 0 4px #cbbfac, 0 5px 0 #0003; position: relative; z-index: 1; text-transform: uppercase; letter-spacing: .02em; }
  .titulo-equipo p { margin: -.35rem auto 0; width: max-content; font: 400 1.35rem var(--titular); color: #ffe08a; -webkit-text-stroke: 5px var(--tinta); paint-order: stroke fill; padding: .5rem 1.8rem .4rem; background: linear-gradient(#8d5a36, #6b4125); border: 3px solid var(--tinta); border-radius: 0 0 14px 14px; box-shadow: inset 0 0 0 2px #b07b4e, 0 5px 0 #0003; }
  .l1, .l2 { position: absolute; z-index: 2; width: 4.8rem; top: -1.4rem; } .l1 { left: -1.6rem; transform: scaleX(-1); } .l2 { right: -1.6rem; }
  .lado { left: 1.2rem; top: 11.6rem; display: grid; gap: .55rem; width: 7.8rem; }
  .lado button, .barra button { position: relative; display: grid; justify-items: center; transition: transform .15s; } .lado button:hover, .barra button:hover { transform: scale(1.07); }
  .lado :global(.icono) { width: 4.5rem; filter: drop-shadow(0 3px 0 #0003); } .lado b { margin-top: -.35rem; font-size: 1.12rem; line-height: 1; }
  .barra { left: 1.2rem; bottom: 0; display: flex; gap: .3rem; padding: 0 1.4rem .6rem; background: linear-gradient(#a96c3f 0 6px, #8d5733 6px 48%, #7f4d2c 48% 50%, #895431 50%); border: 3px solid var(--tinta); border-bottom: 0; border-radius: 16px 16px 0 0; box-shadow: inset 0 0 0 3px #c58c5a; }
  .barra button { width: 7.4rem; margin-top: -1.8rem; font-size: 1.25rem; text-transform: uppercase; } .barra :global(.icono) { width: 5rem; filter: drop-shadow(0 3px 0 #0003); } .barra b { margin-top: -.2rem; }
  .globo { position: absolute; top: 0; right: .9rem; min-width: 1.6rem; height: 1.6rem; padding: 0 .3rem; display: grid; place-content: center; border-radius: 1rem; background: #e0473a; border: 2.5px solid var(--tinta); color: #fff; font: 400 1rem/1 var(--titular); }
  .jugar { right: 1.4rem; bottom: 1.4rem; display: grid; gap: 1.1rem; }
  .placa { width: 16.5rem; height: 8rem; display: grid; justify-items: center; align-content: end; padding: 0 0 .7rem; border: 9px solid #d79b48; border-radius: 22px; box-shadow: 0 0 0 3px var(--tinta), inset 0 0 0 3px var(--tinta), inset 0 8px 0 3px #ffffff4d, 0 8px 0 3px #0004; font-size: 2.3rem; line-height: 1; text-transform: uppercase; transition: transform .15s; }
  .placa:hover { transform: scale(1.03); } .verde { background: linear-gradient(#8fd04f, #4e9f36); } .naranja { background: linear-gradient(#ffb63c, #ea7f1b); }
  .placa :global(.icono) { width: 5.4rem; margin-top: -2.6rem; filter: drop-shadow(0 3px 0 #0003); }
  .nota { position: absolute; right: calc(100% + .2rem); bottom: .9rem; display: flex; align-items: center; gap: .5rem; padding: .35rem 1.3rem .35rem .5rem; background: linear-gradient(#f2c578, #d99d4c); border-radius: 12px 0 0 12px; font-size: 1.2rem; line-height: 1.05; text-transform: uppercase; } .nota :global(.icono) { width: 3.6rem; margin: -.5rem 0; } .nota .globo { right: auto; left: -.6rem; top: -.7rem; }
  @media (max-width: 1240px), (max-height: 740px) {
    .barra button { width: 6.1rem; font-size: 1.02rem; } .barra :global(.icono) { width: 4.2rem; } .placa { width: 13.5rem; height: 6.6rem; font-size: 1.9rem; } .placa :global(.icono) { width: 4.4rem; }
    .nota { font-size: 1rem; bottom: calc(100% + .9rem); right: 0; border-radius: 12px; } .lado :global(.icono) { width: 3.7rem; } .lado b { font-size: 1rem; } .lado { top: 10.4rem; } .titulo-equipo { top: 7.4rem; } h1 { font-size: 2rem; }
    .avatar { width: 6.6rem; height: 6.6rem; } .avatar span { width: 9rem; margin: -1.25rem 0 0 -3.2rem; } .chapa { font-size: 1.25rem; min-width: 12.5rem; }
  }
</style>
