<!--
  Gráfico semanal em SVG: colunas, linha ou área empilhada.
  rotulos: textos do eixo X · series: [{ nome, valores: [] }] · tipo: "colunas" | "linha" | "area"
-->
<script>
  import { CORES } from "./cores.js";
  import { num } from "../formato.js";

  let { rotulos = [], series = [], tipo = "colunas", cores = CORES, formato = (v) => num(v, 0), altura = 200 } = $props();

  let largura = $state(500);
  const esq = 58, dir = 10, topo = 10, base = 26;
  const n = $derived(rotulos.length);
  const plotW = $derived(Math.max(50, largura - esq - dir));
  const plotH = $derived(altura - topo - base);
  // na área empilhada, cada série é somada às anteriores
  const pilhas = $derived.by(() => {
    if (tipo !== "area") return series.map((s) => s.valores);
    const acc = new Array(n).fill(0);
    return series.map((s) => s.valores.map((v, i) => (acc[i] += v)));
  });
  const maximo = $derived(Math.max(1e-9, ...pilhas.flat()));
  const x = (i) => esq + (n <= 1 ? plotW / 2 : (i * plotW) / (n - 1));
  const xc = (i) => esq + ((i + 0.5) * plotW) / Math.max(1, n);
  const y = (v) => topo + plotH - (Math.max(0, v) / maximo) * plotH;
  const marcas = $derived([0, 0.25, 0.5, 0.75, 1].map((f) => f * maximo));
  const cadaRotulo = $derived(Math.max(1, Math.ceil(n / Math.max(1, plotW / 34))));
</script>

<div bind:clientWidth={largura}>
  {#if series.length > 1}
    <div class="legenda">{#each series as s, k}<span><i style:background={cores[k % cores.length]}></i>{s.nome}</span>{/each}</div>
  {/if}
  <svg width={largura} height={altura} role="img">
    {#each marcas as m}
      <line x1={esq} x2={esq + plotW} y1={y(m)} y2={y(m)} stroke="#e3e7ec" />
      <text x={esq - 6} y={y(m) + 3} class="eixo" text-anchor="end">{formato(m)}</text>
    {/each}
    {#each rotulos as r, i}
      {#if i % cadaRotulo === 0}
        <text x={tipo === "colunas" ? xc(i) : x(i)} y={altura - 8} class="eixo" text-anchor="middle">{r}</text>
      {/if}
    {/each}
    {#if tipo === "colunas"}
      {#each series[0]?.valores ?? [] as v, i}
        {@const w = Math.max(2, plotW / Math.max(1, n) - 3)}
        <rect x={xc(i) - w / 2} y={y(v)} width={w} height={Math.max(0, topo + plotH - y(v))} rx="2" fill={cores[0]}>
          <title>{rotulos[i]}: {formato(v)}</title>
        </rect>
      {/each}
    {:else if tipo === "linha"}
      {#each series as s, k}
        <polyline fill="none" stroke={cores[k % cores.length]} stroke-width="2"
                  points={s.valores.map((v, i) => `${x(i)},${y(v)}`).join(" ")} />
        {#each s.valores as v, i}<circle cx={x(i)} cy={y(v)} r="6" fill="transparent"><title>{rotulos[i]}: {formato(v)}</title></circle>{/each}
      {/each}
    {:else}
      {#each [...pilhas.keys()].reverse() as k}
        {@const sup = pilhas[k]}
        {@const inf = k > 0 ? pilhas[k - 1] : new Array(n).fill(0)}
        <path fill={cores[k % cores.length]} stroke="#fff" stroke-width="1"
              d={"M" + sup.map((v, i) => `${x(i)},${y(v)}`).join(" L") + " L" +
                 inf.map((v, i) => `${x(i)},${y(v)}`).reverse().join(" L") + " Z"}>
          <title>{series[k].nome}</title>
        </path>
      {/each}
    {/if}
  </svg>
</div>

<style>
  .eixo { font-size: 10px; fill: #8a93a2; }
  .legenda { display: flex; gap: 12px; flex-wrap: wrap; font-size: 11px; color: #5c6675; margin-bottom: 4px; }
  .legenda i { display: inline-block; width: 10px; height: 10px; border-radius: 2px; margin-right: 4px; vertical-align: -1px; }
</style>
