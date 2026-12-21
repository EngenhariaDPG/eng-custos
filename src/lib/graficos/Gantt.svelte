<!--
  Gráfico de Gantt em SVG (escala em dias corridos, grade semanal).
  linhas: [{ rotulo, ini: "AAAA-MM-DD", fim, etapa: bool, critico: bool, marco: bool, concluido: 0..1 }]
-->
<script>
  import { data, dataCurta } from "../formato.js";

  let { linhas = [], alturaLinha = 22, rotulos = true } = $props();

  let largura = $state(800);
  const dia = 86400000;
  const t = (iso) => new Date(iso + "T00:00:00").getTime();
  const comData = $derived(linhas.filter((l) => l.ini && l.fim));
  const ini0 = $derived.by(() => {
    if (!comData.length) return 0;
    const d = new Date(Math.min(...comData.map((l) => t(l.ini))));
    d.setDate(d.getDate() - ((d.getDay() + 6) % 7)); // segunda-feira
    return d.getTime();
  });
  const fim0 = $derived(comData.length ? Math.max(...comData.map((l) => t(l.fim))) + 7 * dia : 0);
  const rotW = $derived(rotulos ? Math.min(280, largura * 0.3) : 0);
  const plotW = $derived(Math.max(100, largura - rotW - 10));
  const escala = $derived(plotW / Math.max(1, (fim0 - ini0) / dia));
  const x = (ms) => rotW + ((ms - ini0) / dia) * escala;
  const semanas = $derived.by(() => {
    const s = [];
    for (let m = ini0; m <= fim0; m += 7 * dia) s.push(m);
    return s;
  });
  const cadaSemana = $derived(Math.max(1, Math.ceil(34 / (7 * escala))));
  const hoje = Date.now();
</script>

<div bind:clientWidth={largura}>
  <svg width={largura} height={linhas.length * alturaLinha + 26} role="img">
    {#each semanas as s, i}
      <line x1={x(s)} x2={x(s)} y1="18" y2={linhas.length * alturaLinha + 26} stroke="#edf0f4" />
      {#if i % cadaSemana === 0}
        <text x={x(s) + 2} y="12" class="eixo">{dataCurta(new Date(s).toISOString().slice(0, 10))}</text>
      {/if}
    {/each}
    {#if hoje >= ini0 && hoje <= fim0}
      <line x1={x(hoje)} x2={x(hoje)} y1="16" y2={linhas.length * alturaLinha + 26} stroke="#d64545" stroke-dasharray="3 3" />
    {/if}
    {#each linhas as l, i}
      {@const y = 22 + i * alturaLinha}
      {#if rotulos}
        <text x={rotW - 6} y={y + alturaLinha / 2 + 2} class="rot" class:etapa={l.etapa} text-anchor="end">
          {l.rotulo.length > 44 ? l.rotulo.slice(0, 43) + "…" : l.rotulo}
        </text>
      {/if}
      {#if l.ini && l.fim && l.marco}
        {@const cx = x(t(l.fim) + dia)}
        {@const cy = y + alturaLinha / 2}
        <path d="M{cx} {cy - 6} L{cx + 6} {cy} L{cx} {cy + 6} L{cx - 6} {cy} Z" fill={l.critico ? "#d64545" : "#1d2430"}>
          <title>{l.rotulo}: marco em {data(l.fim)}</title>
        </path>
      {:else if l.ini && l.fim}
        {@const x0 = x(t(l.ini))}
        {@const w = Math.max(3, x(t(l.fim) + dia) - x0)}
        {@const cor = l.etapa ? (l.critico ? "#8f1f1f" : "#1f3864") : l.critico ? "#d64545" : "#257de0"}
        <rect x={x0} y={y + (l.etapa ? 3 : 5)} width={w} height={alturaLinha - (l.etapa ? 8 : 10)} rx="2" fill={cor}>
          <title>{l.rotulo}: {data(l.ini)} a {data(l.fim)}{l.critico ? " · crítica" : ""}</title>
        </rect>
        {#if l.concluido > 0}
          <rect x={x0} y={y + alturaLinha / 2 - 1.5} width={w * Math.min(1, l.concluido)} height="3" fill="#fff" opacity="0.85" />
        {/if}
      {/if}
    {/each}
  </svg>
</div>

<style>
  .eixo { font-size: 10px; fill: #8a93a2; }
  .rot { font-size: 11px; fill: #2a313c; }
  .rot.etapa { font-weight: 700; }
</style>
