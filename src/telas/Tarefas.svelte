<!--
  Tarefas: cada serviço é uma tarefa. Quadro (kanban) por status efetivo ou tabela editável.
  O status "Bloqueado"/"Liberado" é calculado pelas pendências; o usuário informa
  Não iniciado / Em andamento / Pausado / Concluído, o % concluído, o responsável e as datas reais.
-->
<script>
  import { app, T, STATUS, salvarRegistro, comCalculo, opcoes, hojeIso } from "../lib/estado.svelte.js";
  import { data, moeda, num, pct } from "../lib/formato.js";
  import Grade from "../lib/Grade.svelte";

  const p = $derived(app.estado.projeto);
  const r = $derived(app.estado.resultado);
  const ex = $derived(r.execucao);
  let modo = $state("quadro");
  let fEtapa = $state("");
  let fResp = $state("");
  let selId = $state(null);
  let selGrade = $state(null);

  const COLUNAS = ["Bloqueado", "Liberado", "Em andamento", "Pausado", "Concluído"];
  const nomePessoa = (c) => p.pessoas.find((x) => x.codigo === c)?.nome ?? c;
  const etapas = $derived(p.eap.filter((e) => e.codigo && !e.codigo.includes(".")));
  // tarefas = serviços com cálculo de custo (_c) e de execução (_x)
  const tarefas = $derived(p.servicos.map((s, i) => ({ ...s, _c: r.servicos[i], _x: ex.servicos[i] }))
    .filter((t) => (!fEtapa || t.sub.split(".")[0] === fEtapa) && (!fResp || t.responsavel === fResp)));
  const sel = $derived(tarefas.find((t) => t.id === selId) ?? null);

  async function alterar(t, campo, valor) {
    const { _c, _x, ...s } = t;
    const novo = { ...s, [campo]: valor };
    // ao iniciar/concluir, preenche a data real se estiver vazia
    if (campo === "status" && valor === "Em andamento" && !novo.inicio_real) novo.inicio_real = hojeIso();
    if (campo === "status" && valor === "Concluído") { novo.pct = 1; if (!novo.fim_real) novo.fim_real = hojeIso(); }
    if (campo === "pct" && valor >= 1) novo.status = "Concluído";
    await salvarRegistro(T.servicos, novo);
  }

  const colGrade = [
    { campo: "codigo", titulo: "Código", largura: 66 },
    { campo: "descricao", titulo: "Tarefa (serviço)", largura: 280 },
    { titulo: "Sub-etapa", largura: 70, valor: (l) => l.sub },
    { campo: "responsavel", titulo: "Responsável", largura: 170, tipo: "lista", opcoes: () => opcoes(p.pessoas, "nome") },
    { campo: "status", titulo: "Status informado", largura: 110, tipo: "lista", opcoes: STATUS },
    { titulo: "Situação", largura: 96, valor: (l) => l._x.status,
      classe: (l) => (l._x.status === "Bloqueado" ? "erro" : "") },
    { campo: "pct", titulo: "% concluído", largura: 70, tipo: "pct", casas: 0 },
    { titulo: "Pendências", largura: 72, tipo: "inteiro", valor: (l) => l._x.pendencias.length,
      classe: (l) => (l._x.pendencias.length ? "erro" : "") },
    { titulo: "Início plan.", largura: 82, tipo: "data", valor: (l) => l._x.ini_plan },
    { titulo: "Fim plan.", largura: 82, tipo: "data", valor: (l) => l._x.fim_plan },
    { campo: "inicio_real", titulo: "Início real", largura: 86, tipo: "data" },
    { campo: "fim_real", titulo: "Fim real", largura: 86, tipo: "data" },
    { titulo: "Atrasada", largura: 60, valor: (l) => (l._x.atrasado ? "Sim" : ""), classe: (l) => (l._x.atrasado ? "erro" : "") },
    { titulo: "HH plan.", largura: 60, tipo: "numero", casas: 0, valor: (l) => l._c.hh },
    { titulo: "Horas reais", largura: 64, tipo: "numero", casas: 0, valor: (l) => l._x.horas_reais },
    { titulo: "Custo plan.", largura: 92, tipo: "moeda0", valor: (l) => l._c.total },
    { titulo: "Custo real", largura: 92, tipo: "moeda0", valor: (l) => l._x.custo_real },
  ];
</script>

<div class="tela">
  <div class="painel barra-ferramentas topo">
    <div class="abas mini">
      <button class:ativa={modo === "quadro"} onclick={() => (modo = "quadro")}>Quadro</button>
      <button class:ativa={modo === "tabela"} onclick={() => (modo = "tabela")}>Tabela</button>
    </div>
    <label>Etapa <select bind:value={fEtapa}><option value="">Todas</option>
      {#each etapas as e}<option value={e.codigo}>{e.codigo} {e.descricao}</option>{/each}</select></label>
    <label>Responsável <select bind:value={fResp}><option value="">Todos</option>
      {#each p.pessoas as pe}<option value={pe.codigo}>{pe.nome}</option>{/each}</select></label>
    <span class="espaco"></span>
    {#each ex.resumo.por_status as [s, n]}<span class="chip {s.replace(' ', '-')}">{s}: {n}</span>{/each}
    <span class="chip atraso">Atrasadas: {ex.resumo.atrasadas}</span>
  </div>

  {#if modo === "tabela"}
    <div class="cresce"><Grade tabela={T.servicos} linhas={tarefas} colunas={colGrade} bind:selecionado={selGrade} podeMover={false} /></div>
  {:else}
    <div class="linha cresce">
      <div class="quadro">
        {#each COLUNAS as col}
          {@const lista = tarefas.filter((t) => t._x.status === col)}
          <div class="coluna">
            <div class="cab {col.replace(' ', '-')}">{col} <b>{lista.length}</b></div>
            <div class="cartoes rolar">
              {#each lista as t (t.id)}
                <button class="cartao" class:sel={selId === t.id} onclick={() => (selId = t.id)}>
                  <div class="l1"><b>{t.codigo}</b><span>{t.sub}</span>{#if t._x.atrasado}<em class="atr">atrasada</em>{/if}</div>
                  <div class="desc">{t.descricao}</div>
                  <div class="l3"><span>{t.responsavel ? nomePessoa(t.responsavel) : "sem responsável"}</span>
                    <span>{data(t._x.ini_plan).slice(0, 5)}–{data(t._x.fim_plan).slice(0, 5)}</span></div>
                  <div class="barra"><i style:width={Math.round((t.pct ?? 0) * 100) + "%"}></i></div>
                  {#if t._x.pendencias.length}<div class="pend">⚑ {t._x.pendencias.length} pendência(s)</div>{/if}
                </button>
              {/each}
            </div>
          </div>
        {/each}
      </div>
      {#if sel}
        <aside class="painel detalhe rolar">
          <div class="dt-cab"><h2>{sel.codigo}</h2><button class="pequeno" onclick={() => (selId = null)}>✕</button></div>
          <p class="nome">{sel.descricao}</p>
          <p class="dica">Sub-etapa {sel.sub} · planejado {data(sel._x.ini_plan)} a {data(sel._x.fim_plan)}</p>
          <div class="campos">
            <label>Responsável
              <select value={sel.responsavel} onchange={(e) => alterar(sel, "responsavel", e.currentTarget.value)}>
                {#each opcoes(p.pessoas, "nome") as o}<option value={o.valor}>{o.rotulo}</option>{/each}
              </select></label>
            <label>Status
              <select value={sel.status || "Não iniciado"} onchange={(e) => alterar(sel, "status", e.currentTarget.value)}>
                {#each STATUS as s}<option>{s}</option>{/each}
              </select></label>
            <label>% concluído
              <input type="range" min="0" max="100" step="5" value={Math.round(sel.pct * 100)}
                     onchange={(e) => alterar(sel, "pct", Number(e.currentTarget.value) / 100)} />
              <b>{pct(sel.pct, 0)}</b></label>
            <label>Início real <input type="date" value={sel.inicio_real ?? ""}
                     onchange={(e) => alterar(sel, "inicio_real", e.currentTarget.value || null)} /></label>
            <label>Fim real <input type="date" value={sel.fim_real ?? ""}
                     onchange={(e) => alterar(sel, "fim_real", e.currentTarget.value || null)} /></label>
          </div>
          <h3>Situação: <span class:ruim={sel._x.status === "Bloqueado"} class:ok={sel._x.status === "Liberado"}>{sel._x.status}</span></h3>
          {#if sel._x.pendencias.length}
            <ul class="pends">
              {#each sel._x.pendencias as pd}
                <li><b>{pd.tipo}</b> {pd.descricao}{#if pd.prazo} <span class="dica">(até {data(pd.prazo)})</span>{/if}</li>
              {/each}
            </ul>
          {:else}<p class="ok">Sem pendências.</p>{/if}
          <h3>Precisa de</h3>
          <p class="lst"><b>Ferramentas:</b> {sel._x.ferramentas.map((c) => p.ferramentas.find((f) => f.codigo === c)?.descricao ?? c).join(", ") || "—"}</p>
          <p class="lst"><b>Qualificações:</b> {sel._x.qualificacoes.map((c) => p.qualificacoes.find((f) => f.codigo === c)?.descricao ?? c).join(", ") || "—"}</p>
          <p class="lst"><b>EPIs:</b> {sel._x.epis.map((c) => p.epis.find((f) => f.codigo === c)?.descricao ?? c).join(", ") || "—"}</p>
          <h3>Números</h3>
          <p class="lst">HH planejadas {num(sel._c.hh, 1)} · horas reais {num(sel._x.horas_reais, 1)}<br />
            Custo planejado {moeda(sel._c.total)} · custo real {moeda(sel._x.custo_real)}</p>
          <p class="dica">Ferramentas, qualificações, EPIs e pré-requisitos do serviço são editados em
            Serviços e composições (abas abaixo dos serviços).</p>
        </aside>
      {/if}
    </div>
  {/if}
</div>

<style>
  .topo { border-radius: 6px; }
  .mini button { padding: 4px 12px; }
  label { display: flex; gap: 6px; align-items: center; font-size: 12px; }
  select, input { border: 1px solid var(--borda-forte); border-radius: 4px; padding: 3px 5px; }
  .chip { font-size: 11px; padding: 2px 8px; border-radius: 10px; background: #e9edf2; }
  .chip.Bloqueado, .cab.Bloqueado { background: #fde2e2; color: #8d1f1f; }
  .chip.Liberado, .cab.Liberado { background: #e0f4ea; color: #0d6b47; }
  .chip.Em-andamento, .cab.Em-andamento { background: #dcebfd; color: #144f99; }
  .chip.Pausado, .cab.Pausado { background: #fff1cf; color: #7a5400; }
  .chip.Concluído, .cab.Concluído { background: #e5e7eb; color: #374151; }
  .chip.atraso { background: #fde2e2; color: #8d1f1f; }
  .quadro { flex: 1; display: grid; grid-template-columns: repeat(5, minmax(180px, 1fr)); gap: 8px; min-width: 0; min-height: 0; }
  .coluna { display: flex; flex-direction: column; min-height: 0; background: #e3e7ed; border-radius: 6px; }
  .cab { padding: 7px 10px; font-weight: 600; border-radius: 6px 6px 0 0; display: flex; justify-content: space-between; }
  .cartoes { padding: 6px; display: flex; flex-direction: column; gap: 6px; flex: 1; }
  .cartao { display: flex; flex-direction: column; align-items: stretch; gap: 3px; text-align: left; background: #fff;
    border: 1px solid var(--borda); padding: 7px 8px; border-radius: 5px; }
  .cartao.sel { border-color: var(--destaque); box-shadow: 0 0 0 2px #1faa7833; }
  .l1, .l3 { display: flex; gap: 6px; justify-content: space-between; font-size: 11px; color: var(--texto-2); }
  .l1 b { color: var(--texto); }
  .desc { font-size: 12px; line-height: 1.25; }
  .atr { color: var(--perigo); font-style: normal; font-weight: 700; }
  .barra { height: 4px; background: #e9edf2; border-radius: 2px; overflow: hidden; }
  .barra i { display: block; height: 100%; background: var(--destaque); }
  .pend { font-size: 11px; color: var(--perigo); }
  .detalhe { width: 380px; flex-shrink: 0; padding: 12px 14px; display: flex; flex-direction: column; gap: 8px; }
  .dt-cab { display: flex; justify-content: space-between; align-items: center; }
  .nome { margin: 0; font-weight: 600; }
  .campos { display: flex; flex-direction: column; gap: 6px; }
  .campos label { justify-content: space-between; }
  .campos select, .campos input[type="date"] { width: 220px; }
  .pends { margin: 0; padding-left: 16px; font-size: 12px; display: flex; flex-direction: column; gap: 3px; }
  .lst { margin: 0; font-size: 12px; }
  p.dica { margin: 0; }
</style>
