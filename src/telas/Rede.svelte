<!--
  Diagrama de rede (PERT / "Network Diagram" do MS Project): uma caixa por tarefa com início e término
  mais cedo e mais tarde, duração e folga. As colunas seguem a ordem das dependências.
  Caixas vermelhas = caminho crítico.
-->
<script>
  import { app } from "../lib/estado.svelte.js";
  import { dataCurta, data, moeda } from "../lib/formato.js";
  import { linhasDoCronograma } from "../lib/cronograma.js";

  const p = $derived(app.estado.projeto);
  const r = $derived(app.estado.resultado);
  let soCriticas = $state(false);
  let escala = $state(1);

  const W = 178, H = 84, GX = 54, GY = 18, MARGEM = 20;

  // tarefas = linhas folha (sub-etapas e etapas sem sub-etapas)
  const todas = $derived(linhasDoCronograma(p, r));
  const tarefas = $derived(todas.filter((l) => !l.resumo && l.ini && (!soCriticas || l.critico)));

  /** predecessoras de cada tarefa, com etapa-resumo expandida para as suas sub-etapas */
  const preds = $derived.by(() => {
    const existe = new Set(tarefas.map((t) => t.codigo));
    const m = new Map();
    for (const t of tarefas) {
      const lista = [];
      // vínculos da própria linha + os da etapa (valem para as sub-etapas)
      const etapa = t.sub ? todas.find((x) => x.codigo === t.etapa) : null;
      for (const v of [...t.vinculos, ...(etapa?.vinculos ?? [])]) {
        if (existe.has(v.codigo)) lista.push({ ...v });
        else for (const s of tarefas.filter((x) => x.etapa === v.codigo && x.sub)) lista.push({ ...v, codigo: s.codigo });
      }
      m.set(t.codigo, lista);
    }
    return m;
  });

  // coluna = maior distância (em número de vínculos) desde o início
  const layout = $derived.by(() => {
    const col = new Map(tarefas.map((t) => [t.codigo, 0]));
    for (let it = 0; it < tarefas.length; it++) {
      let mudou = false;
      for (const t of tarefas)
        for (const v of preds.get(t.codigo)) {
          const c = (col.get(v.codigo) ?? 0) + 1;
          if (c > col.get(t.codigo) && c < 200) { col.set(t.codigo, c); mudou = true; }
        }
      if (!mudou) break;
    }
    const porCol = new Map();
    for (const t of tarefas) {
      const c = col.get(t.codigo);
      if (!porCol.has(c)) porCol.set(c, []);
      porCol.get(c).push(t);
    }
    const pos = new Map();
    for (const [c, lista] of porCol) {
      lista.sort((a, b) => (a.ini < b.ini ? -1 : a.ini > b.ini ? 1 : a.codigo.localeCompare(b.codigo)));
      lista.forEach((t, k) => pos.set(t.codigo, { x: MARGEM + c * (W + GX), y: MARGEM + k * (H + GY) }));
    }
    const nCol = Math.max(0, ...porCol.keys()) + 1;
    const nLin = Math.max(0, ...[...porCol.values()].map((l) => l.length));
    return { pos, largura: MARGEM * 2 + nCol * (W + GX), altura: MARGEM * 2 + nLin * (H + GY) };
  });

  const setas = $derived.by(() => {
    const s = [];
    for (const t of tarefas) {
      const b = layout.pos.get(t.codigo);
      for (const v of preds.get(t.codigo)) {
        const a = layout.pos.get(v.codigo);
        const pr = tarefas.find((x) => x.codigo === v.codigo);
        if (!a || !b || !pr) continue;
        const x1 = a.x + W, y1 = a.y + H / 2, x2 = b.x, y2 = b.y + H / 2;
        const meio = x1 + GX / 2;
        s.push({
          d: x2 > x1 ? `M${x1} ${y1} H${meio} V${y2} H${x2 - 2}` : `M${x1} ${y1} C${x1 + 60} ${y1} ${x2 - 60} ${y2} ${x2 - 2} ${y2}`,
          critica: pr.critico && t.critico,
          rotulo: v.tipo !== "TI" || v.lag ? `${v.tipo}${v.lag > 0 ? "+" + v.lag : v.lag < 0 ? v.lag : ""}` : "",
          lx: meio, ly: (y1 + y2) / 2,
          chave: v.codigo + ">" + t.codigo,
        });
      }
    }
    return s;
  });
</script>

<div class="tela">
  <div class="painel barra-ferramentas">
    <strong>Diagrama de rede</strong>
    <label><input type="checkbox" bind:checked={soCriticas} /> Só caminho crítico</label>
    <button class="pequeno" onclick={() => (escala = Math.max(0.4, escala - 0.15))}>−</button>
    <span class="dica">{Math.round(escala * 100)}%</span>
    <button class="pequeno" onclick={() => (escala = Math.min(1.6, escala + 0.15))}>+</button>
    <span class="espaco"></span>
    <span class="legenda"><i class="crit"></i>crítica <i class="norm"></i>com folga</span>
    <span class="dica">Caixa: início/término mais cedo (em cima) e mais tarde (embaixo)</span>
  </div>
  <div class="painel cresce rolar fundo">
    <svg width={layout.largura * escala} height={layout.altura * escala} viewBox="0 0 {layout.largura} {layout.altura}">
      <defs>
        <marker id="pr" viewBox="0 0 8 8" refX="7" refY="4" markerWidth="7" markerHeight="7" orient="auto">
          <path d="M0 0 L8 4 L0 8 Z" fill="#5a6474" />
        </marker>
        <marker id="pr-c" viewBox="0 0 8 8" refX="7" refY="4" markerWidth="7" markerHeight="7" orient="auto">
          <path d="M0 0 L8 4 L0 8 Z" fill="#d64545" />
        </marker>
      </defs>
      {#each setas as s (s.chave)}
        <path d={s.d} fill="none" stroke={s.critica ? "#d64545" : "#8a94a3"} stroke-width={s.critica ? 1.8 : 1.1}
              marker-end={s.critica ? "url(#pr-c)" : "url(#pr)"} />
        {#if s.rotulo}<text x={s.lx + 3} y={s.ly - 3} class="lag">{s.rotulo}</text>{/if}
      {/each}
      {#each tarefas as t (t.codigo)}
        {@const q = layout.pos.get(t.codigo)}
        {#if q}
          <g transform="translate({q.x},{q.y})">
            <rect width={W} height={H} rx="5" fill={t.critico ? "#fff1f1" : "#fff"}
                  stroke={t.critico ? "#d64545" : "#9aa6b8"} stroke-width={t.critico ? 2 : 1} />
            {#if t.marco}<path d="M{W - 16} 8 l6 6 l-6 6 l-6 -6 Z" fill={t.critico ? "#d64545" : "#1d2430"} />{/if}
            <text x="8" y="15" class="cod">{t.codigo}</text>
            <text x="8" y="29" class="nome">{t.nome.length > 27 ? t.nome.slice(0, 26) + "…" : t.nome}</text>
            <line x1="0" x2={W} y1="36" y2="36" stroke="#e3e7ed" />
            <text x="8" y="50" class="v">Início {dataCurta(t.ini)}</text>
            <text x={W - 8} y="50" class="v" text-anchor="end">Fim {dataCurta(t.fim)}</text>
            <text x="8" y="64" class="v tarde">Tarde {dataCurta(t.iniTarde)}</text>
            <text x={W - 8} y="64" class="v tarde" text-anchor="end">{dataCurta(t.fimTarde)}</text>
            <text x="8" y="78" class="v">Dur. {t.dias} d.u.</text>
            <text x={W - 8} y="78" class="v" class:folga0={t.folga === 0} text-anchor="end">Folga {t.folga}</text>
            <title>{t.codigo} {t.nome}
Mais cedo: {data(t.ini)} a {data(t.fim)}
Mais tarde: {data(t.iniTarde)} a {data(t.fimTarde)}
Folga total {t.folga} d.u. · livre {t.folgaLivre} d.u. · {moeda(t.custo)}</title>
          </g>
        {/if}
      {/each}
    </svg>
  </div>
</div>

<style>
  .fundo { background: #f7f8fa; }
  label { display: inline-flex; gap: 4px; align-items: center; font-size: 12px; }
  .legenda { font-size: 12px; display: inline-flex; gap: 6px; align-items: center; }
  .legenda i { display: inline-block; width: 14px; height: 10px; border-radius: 2px; border: 1.5px solid #9aa6b8; }
  .legenda i.crit { border-color: #d64545; background: #fff1f1; }
  svg { display: block; }
  .cod { font-size: 11px; font-weight: 700; fill: #1d2430; }
  .nome { font-size: 11px; fill: #2a313c; }
  .v { font-size: 10px; fill: #4a5363; }
  .tarde { fill: #8a93a2; }
  .folga0 { fill: #d64545; font-weight: 700; }
  .lag { font-size: 9.5px; fill: #5a6474; }
</style>
