<!--
  Gantt interativo (no estilo do MS Project / Eng Project):
  - tabela à esquerda (código, nome, duração, início, término, predecessoras, % concluído) com edição;
  - gráfico à direita com escala de tempo em dia / semana / mês;
  - arrastar a barra = mudar o início (vira restrição "Não iniciar antes de");
    arrastar a ponta direita = mudar a duração;
  - setas de vínculo, caminho crítico em vermelho, linha de base em cinza, marcos em losango, linha de hoje;
  - Ctrl+clique seleciona várias linhas para "Vincular" (término-início em sequência) ou "Desvincular".
-->
<script>
  import { app, T, salvarRegistro, ajustarTarefa, vincular, desvincular, salvarLinhaBase, exportarXml,
    nivelarRecursos, limparNivelamento }
    from "../lib/estado.svelte.js";
  import { data, dataCurta, num, moeda, pct } from "../lib/formato.js";
  import { DIA, ms, iso, somaDias, calendario, linhasDoCronograma, nomeMes } from "../lib/cronograma.js";

  const p = $derived(app.estado.projeto);
  const r = $derived(app.estado.resultado);
  const cal = $derived(calendario(p));

  // ---- opções de exibição ----
  let zoom = $state("semana");          // dia | semana | mes
  let mostrarCritico = $state(true);
  let mostrarBase = $state(true);
  let mostrarFolga = $state(false);
  let soCriticas = $state(false);
  let recolhidas = $state(new Set());   // etapas recolhidas
  let selecao = $state([]);             // códigos selecionados (ordem do clique)

  const PX = { dia: 26, semana: 9, mes: 3.2 };
  const pxDia = $derived(PX[zoom]);
  const ALT = 26;       // altura da linha
  const CAB = 40;       // altura do cabeçalho da escala

  const todas = $derived(linhasDoCronograma(p, r));
  const linhas = $derived(
    todas.filter((l) => (!l.sub || !recolhidas.has(l.etapa)) && (!soCriticas || l.critico || (l.resumo && todas.some((x) => x.etapa === l.etapa && x.sub && x.critico)))),
  );
  const posicao = $derived(new Map(linhas.map((l, i) => [l.codigo, i])));

  // ---- escala de tempo ----
  const t0 = $derived.by(() => {
    const datas = todas.filter((l) => l.ini).map((l) => ms(l.ini));
    const d = new Date(datas.length ? Math.min(...datas, ms(p.config.data_inicio)) : ms(p.config.data_inicio));
    d.setDate(d.getDate() - ((d.getDay() + 6) % 7) - 7); // segunda-feira, uma semana antes
    return d.getTime();
  });
  const t1 = $derived.by(() => {
    const datas = todas.flatMap((l) => [l.fim, l.base?.fim, l.registro.data_limite].filter(Boolean)).map(ms);
    return (datas.length ? Math.max(...datas) : t0 + 60 * DIA) + 21 * DIA;
  });
  const nDias = $derived(Math.round((t1 - t0) / DIA));
  const larguraGrafico = $derived(nDias * pxDia);
  const x = (isoData) => ((ms(isoData) - t0) / DIA) * pxDia;
  const xFim = (isoData) => x(isoData) + pxDia; // fim do dia

  const diasEscala = $derived(Array.from({ length: nDias }, (_, k) => iso(t0 + k * DIA + 3600000)));
  const meses = $derived.by(() => {
    const m = [];
    let atual = null;
    diasEscala.forEach((d, k) => {
      const chave = d.slice(0, 7);
      if (chave !== atual) { m.push({ k, rotulo: nomeMes(ms(d)) }); atual = chave; }
    });
    return m;
  });
  const hoje = iso(Date.now());

  // ---- seleção ----
  function clicar(e, l) {
    if (e.ctrlKey || e.metaKey) {
      selecao = selecao.includes(l.codigo) ? selecao.filter((c) => c !== l.codigo) : [...selecao, l.codigo];
    } else if (e.shiftKey && selecao.length) {
      const a = linhas.findIndex((x) => x.codigo === selecao.at(-1));
      const b = linhas.findIndex((x) => x.codigo === l.codigo);
      const [i, j] = a < b ? [a, b] : [b, a];
      selecao = [...new Set([...selecao, ...linhas.slice(i, j + 1).map((x) => x.codigo)])];
    } else {
      selecao = [l.codigo];
    }
  }
  const selecionada = $derived(todas.find((l) => l.codigo === selecao.at(-1)) ?? null);

  function alternar(etapa) {
    const s = new Set(recolhidas);
    s.has(etapa) ? s.delete(etapa) : s.add(etapa);
    recolhidas = s;
  }

  // ---- edição na tabela ----
  async function editar(l, campo, valor) {
    if (l.registro[campo] === valor) return;
    await salvarRegistro(T.eap, { ...l.registro, [campo]: valor });
  }

  // ---- arrastar barras ----
  let arraste = $state(null); // { l, modo: "mover"|"esticar", x0, dx }
  function iniciarArraste(e, l, modo) {
    if (l.resumo || !l.ini) return;
    e.stopPropagation();
    e.preventDefault();
    selecao = [l.codigo];
    arraste = { l, modo, x0: e.clientX, dx: 0 };
    e.currentTarget.setPointerCapture?.(e.pointerId);
  }
  function moverArraste(e) {
    if (arraste) arraste.dx = e.clientX - arraste.x0;
  }
  async function soltar() {
    if (!arraste) return;
    const { l, modo, dx } = arraste;
    arraste = null;
    const dias = Math.round(dx / pxDia);
    if (dias === 0) return;
    if (modo === "mover") await ajustarTarefa(l.codigo, { inicio: somaDias(l.ini, dias), inicioAtual: l.ini });
    else await ajustarTarefa(l.codigo, { fim: somaDias(l.fim, dias), inicioAtual: l.ini });
  }
  /** deslocamento visual durante o arraste */
  const desloc = (l) => (arraste && arraste.l.codigo === l.codigo ? Math.round(arraste.dx / pxDia) * pxDia : 0);
  const dicaArraste = $derived.by(() => {
    if (!arraste) return "";
    const d = Math.round(arraste.dx / pxDia);
    return arraste.modo === "mover"
      ? `Início: ${data(somaDias(arraste.l.ini, d))}`
      : `Término: ${data(somaDias(arraste.l.fim, d))}`;
  });

  // ---- setas de vínculo ----
  const setas = $derived.by(() => {
    const out = [];
    for (const l of linhas) {
      const i = posicao.get(l.codigo);
      for (const v of l.vinculos) {
        // predecessora = linha visível com esse código (ou a etapa resumo)
        const j = posicao.get(v.codigo);
        const pr = j !== undefined ? linhas[j] : null;
        if (!pr || !pr.ini || !l.ini) continue;
        const deFim = v.tipo === "TI" || v.tipo === "TT";
        const paraIni = v.tipo === "TI" || v.tipo === "II";
        const xa = deFim ? xFim(pr.fim) : x(pr.ini);
        const ya = CAB + j * ALT + ALT / 2;
        const xb = paraIni ? x(l.ini) : xFim(l.fim);
        const yb = CAB + i * ALT + ALT / 2;
        const critica = mostrarCritico && pr.critico && l.critico;
        // caminho em cotovelo: sai para a direita (ou esquerda), desce, entra pela ponta
        const saida = deFim ? xa + 6 : xa - 6;
        const entrada = paraIni ? xb - 6 : xb + 6;
        let d;
        if ((paraIni && entrada >= saida) || (!paraIni && entrada <= saida && !deFim)) {
          d = `M${xa} ${ya} H${saida} V${yb} H${xb}`;
        } else {
          const meio = yb > ya ? CAB + i * ALT + 2 : CAB + i * ALT + ALT - 2;
          d = `M${xa} ${ya} H${saida} V${meio} H${entrada} V${yb} H${xb}`;
        }
        out.push({ d, critica, ponta: paraIni ? "dir" : "esq", xb, yb, chave: `${v.codigo}>${l.codigo}` });
      }
    }
    return out;
  });

  // vermelho = crítica; verde-azulado = agendamento manual; azul = normal
  const corBarra = (l) => (mostrarCritico && l.critico ? "#d64545" : l.registro.manual ? "#2f9e8f" : "#3b82d6");
  const temNivelamento = $derived(p.eap.some((e) => e.atraso_nivel > 0));
  const totalCriticas = $derived(todas.filter((l) => l.critico && !l.resumo).length);

  function irParaHoje() {
    const el = document.querySelector(".gantt-grafico");
    if (el) el.scrollLeft = Math.max(0, x(hoje) - 200);
  }
</script>

<svelte:window onpointermove={moverArraste} onpointerup={soltar} />

<div class="tela">
  <div class="painel barra-ferramentas">
    <strong>Gantt</strong>
    <div class="grupo-bt">
      {#each [["dia", "Dia"], ["semana", "Semana"], ["mes", "Mês"]] as [z, n]}
        <button class="pequeno" class:on={zoom === z} onclick={() => (zoom = z)}>{n}</button>
      {/each}
    </div>
    <button class="pequeno" onclick={irParaHoje}>Hoje</button>
    <span class="sep"></span>
    <label><input type="checkbox" bind:checked={mostrarCritico} /> Caminho crítico</label>
    <label><input type="checkbox" bind:checked={mostrarFolga} /> Folga</label>
    <label><input type="checkbox" bind:checked={mostrarBase} /> Linha de base</label>
    <label><input type="checkbox" bind:checked={soCriticas} /> Só críticas</label>
    <span class="sep"></span>
    <button class="pequeno" disabled={selecao.length < 2} onclick={() => vincular(selecao)}
            title="Liga as linhas selecionadas em sequência (término-início), na ordem em que foram clicadas">⛓ Vincular</button>
    <button class="pequeno" disabled={selecao.length < 2} onclick={() => desvincular(selecao)}>✂ Desvincular</button>
    <button class="pequeno" onclick={() => (recolhidas = new Set(todas.filter((l) => l.resumo).map((l) => l.codigo)))}>Recolher</button>
    <button class="pequeno" onclick={() => (recolhidas = new Set())}>Expandir</button>
    <span class="sep"></span>
    <button class="pequeno" onclick={nivelarRecursos}
            title="Atrasa tarefas até a mão de obra de cada função caber nas pessoas cadastradas (veja Uso de recursos)">⚖ Nivelar recursos</button>
    <button class="pequeno" disabled={!temNivelamento} onclick={limparNivelamento}>Limpar nivelamento</button>
    <span class="espaco"></span>
    <button class="pequeno" onclick={salvarLinhaBase}>Salvar linha de base</button>
    <button class="pequeno" onclick={exportarXml}>Exportar MS Project (XML)…</button>
  </div>

  <div class="painel area">
    <!-- uma única rolagem vertical para tabela e gráfico -->
    <div class="rolagem">
      <div class="tabela" style:min-height="{CAB + linhas.length * ALT}px">
        <div class="cab" style:height="{CAB}px">
          <span class="c-cod">Código</span><span class="c-nome">Nome da tarefa</span><span class="c-dur">Dur.</span>
          <span class="c-dt">Início</span><span class="c-dt">Término</span><span class="c-pred">Predecessoras</span>
          <span class="c-pct">%</span>
        </div>
        {#each linhas as l (l.codigo)}
          <!-- svelte-ignore a11y_click_events_have_key_events -->
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div class="lin" class:resumo={l.resumo} class:sel={selecao.includes(l.codigo)} class:crit={mostrarCritico && l.critico}
               style:height="{ALT}px" onclick={(e) => clicar(e, l)}>
            <span class="c-cod">
              {#if l.resumo}<button class="seta" onclick={(e) => { e.stopPropagation(); alternar(l.codigo); }}>{recolhidas.has(l.codigo) ? "▸" : "▾"}</button>{/if}
              {l.codigo}
            </span>
            <span class="c-nome" class:recuo={l.sub} title={l.nome}>
              {#if l.registro.manual}<span class="selo" title="Agendamento manual">M</span>{/if}
              {#if l.registro.atraso_nivel > 0}<span class="selo nivel" title="Atrasada {l.registro.atraso_nivel} d.u. pelo nivelamento">⚖{l.registro.atraso_nivel}</span>{/if}
              {l.marco ? "◆ " : ""}{l.nome}</span>
            <span class="c-dur">
              {#if l.resumo}{l.dias}d{:else}
                {#key l.registro.duracao}
                  <input value={l.registro.duracao} onchange={(e) => editar(l, "duracao", Math.max(0, Math.round(Number(e.currentTarget.value) || 0)))} />
                {/key}
              {/if}
            </span>
            <span class="c-dt">{data(l.ini)}</span>
            <span class="c-dt">{data(l.fim)}</span>
            <span class="c-pred">
              {#key l.registro.predecessoras}
                <input value={l.registro.predecessoras} placeholder="—"
                       onchange={(e) => editar(l, "predecessoras", e.currentTarget.value.trim())} />
              {/key}
            </span>
            <span class="c-pct">{l.concluido > 0 ? Math.round(l.concluido * 100) + "%" : ""}</span>
          </div>
        {/each}
      </div>

      <div class="gantt-grafico">
        <svg width={larguraGrafico} height={CAB + linhas.length * ALT + 4} class:arrastando={!!arraste}>
          <defs>
            <marker id="ponta" viewBox="0 0 8 8" refX="7" refY="4" markerWidth="7" markerHeight="7" orient="auto-start-reverse">
              <path d="M0 0 L8 4 L0 8 Z" fill="#4a5568" />
            </marker>
            <marker id="ponta-crit" viewBox="0 0 8 8" refX="7" refY="4" markerWidth="7" markerHeight="7" orient="auto-start-reverse">
              <path d="M0 0 L8 4 L0 8 Z" fill="#d64545" />
            </marker>
          </defs>

          <!-- dias não úteis -->
          {#if zoom !== "mes"}
            {#each diasEscala as d, k}
              {#if !cal.util(d)}
                <rect x={k * pxDia} y={CAB} width={pxDia} height={linhas.length * ALT + 4}
                      fill={cal.feriado(d) ? "#fde9e9" : "#f1f3f6"} />
              {/if}
            {/each}
          {/if}

          <!-- escala: meses em cima, semanas ou dias embaixo -->
          <rect x="0" y="0" width={larguraGrafico} height={CAB} fill="#fafbfc" />
          {#each meses as m}
            <line x1={m.k * pxDia} x2={m.k * pxDia} y1="0" y2={CAB} stroke="#d3d8e0" />
            <text x={m.k * pxDia + 4} y="14" class="escala forte">{m.rotulo}</text>
          {/each}
          {#each diasEscala as d, k}
            {@const dow = (new Date(d + "T00:00:00").getDay() + 6) % 7}
            {#if zoom === "dia"}
              <line x1={k * pxDia} x2={k * pxDia} y1="22" y2={CAB + linhas.length * ALT} stroke="#eef1f4" />
              <text x={k * pxDia + pxDia / 2} y="34" text-anchor="middle" class="escala">{d.slice(8)}</text>
            {:else if dow === 0}
              <line x1={k * pxDia} x2={k * pxDia} y1="22" y2={CAB + linhas.length * ALT} stroke="#e6e9ee" />
              {#if zoom === "semana"}<text x={k * pxDia + 3} y="34" class="escala">{dataCurta(d)}</text>{/if}
            {/if}
          {/each}
          <line x1="0" x2={larguraGrafico} y1={CAB} y2={CAB} stroke="#d3d8e0" />

          <!-- linhas zebradas e seleção -->
          {#each linhas as l, i (l.codigo)}
            {#if selecao.includes(l.codigo)}
              <rect x="0" y={CAB + i * ALT} width={larguraGrafico} height={ALT} fill="#d7ecff" opacity="0.6" />
            {/if}
          {/each}

          <!-- data-limite (prazo) -->
          {#each linhas as l, i (l.codigo)}
            {#if l.registro.data_limite}
              {@const xl = xFim(l.registro.data_limite)}
              <path d="M{xl} {CAB + i * ALT + 4} v{ALT - 8} M{xl - 4} {CAB + i * ALT + 4} h4" stroke="#2f855a" stroke-width="2" fill="none">
                <title>Data-limite: {data(l.registro.data_limite)}</title>
              </path>
            {/if}
          {/each}

          <!-- vínculos -->
          {#each setas as s (s.chave)}
            <path d={s.d} fill="none" stroke={s.critica ? "#d64545" : "#4a5568"} stroke-width="1.2"
                  marker-end={s.critica ? "url(#ponta-crit)" : "url(#ponta)"} opacity="0.8" />
          {/each}

          <!-- barras -->
          {#each linhas as l, i (l.codigo)}
            {@const y = CAB + i * ALT}
            {#if mostrarBase && l.base?.ini && l.base?.fim}
              <rect x={x(l.base.ini)} y={y + ALT - 8} width={Math.max(3, xFim(l.base.fim) - x(l.base.ini))} height="4" rx="1" fill="#9aa3b2">
                <title>Linha de base: {data(l.base.ini)} a {data(l.base.fim)}</title>
              </rect>
            {/if}
            {#if l.ini && l.fim}
              {#if l.marco}
                {@const cx = xFim(l.fim) + desloc(l)}
                {@const cy = y + ALT / 2 - 2}
                <!-- svelte-ignore a11y_no_static_element_interactions -->
                <path d="M{cx} {cy - 7} L{cx + 7} {cy} L{cx} {cy + 7} L{cx - 7} {cy} Z" class="arrastavel"
                      fill={mostrarCritico && l.critico ? "#d64545" : "#1d2430"} onpointerdown={(e) => iniciarArraste(e, l, "mover")}>
                  <title>{l.codigo} {l.nome} — marco em {data(l.fim)}</title>
                </path>
                <text x={cx + 10} y={cy + 4} class="rotulo">{dataCurta(l.fim)}</text>
              {:else if l.resumo}
                {@const x0 = x(l.ini)}
                {@const x1 = xFim(l.fim)}
                <path d="M{x0} {y + 7} H{x1} V{y + 15} L{x1 - 5} {y + 11} H{x0 + 5} L{x0} {y + 15} Z"
                      fill={mostrarCritico && l.critico ? "#8f1f1f" : "#1d2430"}>
                  <title>{l.codigo} {l.nome}: {data(l.ini)} a {data(l.fim)} · {moeda(l.custo)}</title>
                </path>
              {:else}
                {@const x0 = x(l.ini) + (arraste?.modo === "mover" ? desloc(l) : 0)}
                {@const w = Math.max(4, xFim(l.fim) - x(l.ini) + (arraste?.modo === "esticar" ? desloc(l) : 0))}
                {#if mostrarFolga && l.folga > 0 && l.fimTarde}
                  <rect x={xFim(l.fim)} y={y + ALT / 2 - 1} width={Math.max(0, xFim(l.fimTarde) - xFim(l.fim))} height="2" fill="#a0aec0">
                    <title>Folga total: {l.folga} d.u.</title>
                  </rect>
                {/if}
                <!-- svelte-ignore a11y_no_static_element_interactions -->
                <g class="arrastavel" onpointerdown={(e) => iniciarArraste(e, l, "mover")}>
                  <rect x={x0} y={y + 5} width={w} height={ALT - 13} rx="3" fill={corBarra(l)} />
                  {#if l.concluido > 0}
                    <rect x={x0} y={y + ALT / 2 - 3} width={w * Math.min(1, l.concluido)} height="4" fill="#16324f" opacity="0.75" />
                  {/if}
                  <title>{l.codigo} {l.nome}
{data(l.ini)} a {data(l.fim)} · {l.dias} d.u. · folga {l.folga} d.u.{l.critico ? " · CRÍTICA" : ""}
{moeda(l.custo)} · {num(l.hh, 0)} HH · {pct(l.concluido, 0)} concluído
Arraste para mudar o início; arraste a ponta direita para mudar a duração.</title>
                </g>
                <!-- svelte-ignore a11y_no_static_element_interactions -->
                <rect x={x0 + w - 5} y={y + 5} width="8" height={ALT - 13} fill="transparent" class="ponta"
                      onpointerdown={(e) => iniciarArraste(e, l, "esticar")} />
                {#if zoom !== "mes" || w > 60}
                  <text x={x0 + w + 6} y={y + ALT / 2 + 2} class="rotulo">{l.nome.length > 30 ? l.nome.slice(0, 29) + "…" : l.nome}</text>
                {/if}
              {/if}
            {/if}
          {/each}

          <!-- hoje -->
          {#if ms(hoje) >= t0 && ms(hoje) <= t1}
            <line x1={x(hoje)} x2={x(hoje)} y1={CAB - 6} y2={CAB + linhas.length * ALT} stroke="#d64545" stroke-width="1.5" stroke-dasharray="4 3" />
            <text x={x(hoje) + 3} y={CAB - 8} class="hoje">hoje</text>
          {/if}
        </svg>
      </div>
    </div>
  </div>

  <div class="painel rodape">
    {#if arraste}
      <strong>{arraste.l.codigo}</strong> {dicaArraste}
    {:else if selecionada}
      <strong>{selecionada.codigo}</strong> {selecionada.nome} ·
      {data(selecionada.ini)} → {data(selecionada.fim)} · {selecionada.dias} d.u. ·
      folga total {selecionada.folga} / livre {selecionada.folgaLivre} d.u.
      {#if selecionada.critico}<span class="ruim">· crítica</span>{/if}
      {#if selecionada.registro.restricao && selecionada.registro.restricao !== "O mais cedo possível"}
        · {selecionada.registro.restricao} {data(selecionada.registro.restricao_data)}
        <button class="pequeno" onclick={() => editar(selecionada, "restricao", "")}>Tirar restrição</button>
      {/if}
      {#if selecionada.registro.atraso_nivel > 0}· atraso de nivelamento {selecionada.registro.atraso_nivel} d.u.{/if}
      {#if selecionada.registro.manual}· agendamento manual{/if}
      {#if selecionada.avisos.length}<span class="alerta">· {selecionada.avisos.join("; ")}</span>{/if}
    {:else}
      {linhas.length} linhas · {totalCriticas} tarefas críticas · término {data(r.resumo.data_fim)} ({r.resumo.prazo_du} d.u.)
      <span class="dica">· Ctrl+clique para selecionar várias e vincular</span>
    {/if}
  </div>
</div>

<style>
  .grupo-bt { display: inline-flex; }
  .grupo-bt button { border-radius: 0; margin-left: -1px; }
  .grupo-bt button:first-child { border-radius: 4px 0 0 4px; }
  .grupo-bt button:last-child { border-radius: 0 4px 4px 0; }
  .grupo-bt button.on { background: var(--destaque); border-color: var(--destaque); color: #fff; }
  .sep { width: 1px; height: 18px; background: var(--borda); }
  label { display: inline-flex; gap: 4px; align-items: center; font-size: 12px; }
  .area { flex: 1; min-height: 0; overflow: hidden; display: flex; }
  .rolagem { flex: 1; overflow-y: auto; overflow-x: hidden; display: flex; align-items: flex-start; }
  .tabela { width: 640px; flex-shrink: 0; border-right: 2px solid var(--borda-forte); background: #fff; position: sticky; left: 0; }
  .cab { display: flex; align-items: flex-end; padding-bottom: 4px; font-size: 11px; color: var(--texto-2); font-weight: 600;
    background: #fafbfc; border-bottom: 1px solid var(--borda); position: sticky; top: 0; z-index: 2; }
  .lin { display: flex; align-items: center; border-bottom: 1px solid #f0f2f5; font-size: 12px; cursor: default; }
  .lin:hover { background: #f7f9fc; }
  .lin.sel { background: var(--sel); }
  .lin.resumo { font-weight: 600; background: var(--etapa-fundo); }
  .lin.resumo.sel { background: #c6def7; }
  .lin.crit .c-cod { color: var(--perigo); }
  .lin span, .cab span { padding: 0 5px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .c-cod { width: 72px; display: flex; align-items: center; gap: 2px; }
  .c-nome { flex: 1; min-width: 0; }
  .c-nome.recuo { padding-left: 16px !important; }
  .c-dur { width: 44px; text-align: right; }
  .c-dt { width: 84px; }
  .c-pred { width: 110px; }
  .c-pct { width: 38px; text-align: right; }
  .lin input { width: 100%; border: 1px solid transparent; background: transparent; padding: 1px 3px; font-size: 12px;
    color: var(--entrada); border-radius: 3px; }
  .c-dur input { text-align: right; }
  .lin input:hover { border-color: var(--borda); background: #fff; }
  .lin input:focus { border-color: var(--destaque); background: #fff; outline: none; }
  .selo { display: inline-block; font-size: 9.5px; font-weight: 700; padding: 0 3px; margin-right: 3px; border-radius: 3px;
    background: #e8ecf2; color: #3a4352; padding-left: 3px !important; }
  .selo.nivel { background: #fff1d6; color: #8a5a00; }
  .seta { border: none; background: none; padding: 0 2px; font-size: 11px; }
  .gantt-grafico { flex: 1; overflow-x: auto; overflow-y: hidden; }
  svg { display: block; user-select: none; }
  svg.arrastando { cursor: grabbing; }
  .arrastavel { cursor: grab; }
  .ponta { cursor: ew-resize; }
  .escala { font-size: 10px; fill: #6b7584; }
  .escala.forte { font-weight: 600; fill: #3a4352; font-size: 11px; }
  .rotulo { font-size: 10.5px; fill: #4a5363; pointer-events: none; }
  .hoje { font-size: 10px; fill: #d64545; }
  .rodape { padding: 7px 12px; font-size: 12px; display: flex; gap: 6px; align-items: center; flex-wrap: wrap; }
</style>
