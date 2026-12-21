<!--
  Barras horizontais (simples, agrupadas ou empilhadas) em SVG.
  itens:  [{ rotulo, valores: [n, ...] }] · series: nomes das séries (legenda quando > 1)
-->
<script>
  import { CORES } from "./cores.js";
  import { moeda } from "../formato.js";

  let { itens = [], series = [""], cores = CORES, empilhado = false, formato = (v) => moeda(v), barra = 18 } = $props();

  let largura = $state(500);
  const rotW = $derived(Math.min(240, largura * 0.38));
  const plotW = $derived(Math.max(60, largura - rotW - 70));
  const totalItem = (it) => (empilhado ? it.valores.reduce((a, b) => a + Math.max(0, b), 0) : Math.max(0, ...it.valores));
  const maximo = $derived(Math.max(1e-9, ...itens.map(totalItem)));
  const passo = $derived(empilhado || series.length === 1 ? barra + 8 : barra * series.length + 10);
  const altura = $derived(itens.length * passo + 28);
  const escala = (v) => (Math.max(0, v) / maximo) * plotW;
  const marcas = $derived([0, 0.25, 0.5, 0.75, 1].map((f) => f * maximo));
</script>

<div class="g" bind:clientWidth={largura}>
  {#if series.length > 1}
    <div class="legenda">{#each series as s, k}<span><i style:background={cores[k % cores.length]}></i>{s}</span>{/each}</div>
  {/if}
  <svg width={largura} height={altura} role="img">
    {#each marcas as m}
      <line x1={rotW + escala(m)} x2={rotW + escala(m)} y1="0" y2={altura - 20} stroke="#e3e7ec" />
      <text x={rotW + escala(m)} y={altura - 6} class="eixo" text-anchor="middle">{formato(m).replace("R$ ", "")}</text>
    {/each}
    {#each itens as it, i}
      {@const y0 = i * passo + 4}
      <text x={rotW - 8} y={y0 + (empilhado || series.length === 1 ? barra : barra * series.length) / 2 + 4}
            class="rot" text-anchor="end">{it.rotulo.length > 40 ? it.rotulo.slice(0, 39) + "…" : it.rotulo}<title>{it.rotulo}</title></text>
      {#if empilhado}
        {#each it.valores as v, k}
          {@const x = it.valores.slice(0, k).reduce((a, b) => a + escala(b), 0)}
          {#if v > 0}
            <rect x={rotW + x} y={y0} width={Math.max(0, escala(v) - 1)} height={barra} rx="2" fill={cores[k % cores.length]}>
              <title>{it.rotulo} — {series[k]}: {formato(v)}</title>
            </rect>
          {/if}
        {/each}
        <text x={rotW + escala(totalItem(it)) + 4} y={y0 + barra / 2 + 4} class="val">{formato(totalItem(it))}</text>
      {:else}
        {#each it.valores as v, k}
          {@const y = y0 + (series.length > 1 ? k * barra : 0)}
          <rect x={rotW} y={y} width={Math.max(0, escala(v))} height={barra - (series.length > 1 ? 2 : 0)} rx="2"
                fill={cores[k % cores.length]}><title>{it.rotulo}{series[k] ? " — " + series[k] : ""}: {formato(v)}</title></rect>
          <text x={rotW + escala(v) + 4} y={y + barra / 2 + 3} class="val">{formato(v)}</text>
        {/each}
      {/if}
    {/each}
  </svg>
</div>

<style>
  .g { width: 100%; }
  .rot { font-size: 11px; fill: #2a313c; }
  .val { font-size: 10px; fill: #5c6675; }
  .eixo { font-size: 10px; fill: #8a93a2; }
  .legenda { display: flex; gap: 12px; flex-wrap: wrap; font-size: 11px; color: #5c6675; margin-bottom: 4px; }
  .legenda i { display: inline-block; width: 10px; height: 10px; border-radius: 2px; margin-right: 4px; vertical-align: -1px; }
</style>
