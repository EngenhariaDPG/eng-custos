<!-- Pizza ou rosca em SVG com legenda (rótulo, valor e %). itens: [{ rotulo, valor }] -->
<script>
  import { CORES } from "./cores.js";
  import { moeda, pct } from "../formato.js";

  let { itens = [], rosca = false, cores = CORES, formato = (v) => moeda(v) } = $props();

  const R = 80;
  const total = $derived(itens.reduce((a, b) => a + Math.max(0, b.valor), 0));
  const fatias = $derived.by(() => {
    let ang = -Math.PI / 2;
    return itens.map((it, i) => {
      const f = total > 0 ? Math.max(0, it.valor) / total : 0;
      const a0 = ang;
      ang += f * Math.PI * 2;
      return { ...it, f, a0, a1: ang, cor: cores[i % cores.length] };
    });
  });
  function arco(a0, a1) {
    if (a1 - a0 >= Math.PI * 2 - 1e-6) a1 = a0 + Math.PI * 2 - 1e-4;
    const p = (a) => `${100 + R * Math.cos(a)},${100 + R * Math.sin(a)}`;
    return `M100,100 L${p(a0)} A${R},${R} 0 ${a1 - a0 > Math.PI ? 1 : 0} 1 ${p(a1)} Z`;
  }
</script>

<div class="p">
  <svg viewBox="0 0 200 200" width="190" height="190" role="img">
    {#each fatias as s}
      {#if s.f > 0}
        <path d={arco(s.a0, s.a1)} fill={s.cor} stroke="#fff" stroke-width="1.5"><title>{s.rotulo}: {formato(s.valor)} ({pct(s.f)})</title></path>
        {#if s.f > 0.05}
          {@const am = (s.a0 + s.a1) / 2}
          <text x={100 + (rosca ? 67 : 56) * Math.cos(am)} y={104 + (rosca ? 67 : 56) * Math.sin(am)} class="pc">{Math.round(s.f * 100)}%</text>
        {/if}
      {/if}
    {/each}
    {#if rosca}
      <circle cx="100" cy="100" r="46" fill="#fff" />
      <text x="100" y="97" class="tot1">Total</text>
      <text x="100" y="113" class="tot2">{formato(total)}</text>
    {/if}
  </svg>
  <ul>
    {#each fatias as s}
      <li><i style:background={s.cor}></i><span class="r">{s.rotulo}</span><span class="v">{formato(s.valor)}</span><span class="v2">{pct(s.f)}</span></li>
    {/each}
  </ul>
</div>

<style>
  .p { display: flex; align-items: center; gap: 14px; }
  .pc { font-size: 10px; fill: #fff; font-weight: 700; text-anchor: middle; }
  .tot1 { font-size: 9px; fill: #8a93a2; text-anchor: middle; }
  .tot2 { font-size: 11px; fill: #1d2430; font-weight: 700; text-anchor: middle; }
  ul { list-style: none; margin: 0; padding: 0; font-size: 12px; flex: 1; min-width: 0; }
  li { display: grid; grid-template-columns: 14px 1fr auto 48px; gap: 6px; align-items: center; padding: 2px 0; }
  li i { width: 10px; height: 10px; border-radius: 2px; }
  .r { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .v { text-align: right; color: #2a313c; }
  .v2 { text-align: right; color: #8a93a2; }
</style>
