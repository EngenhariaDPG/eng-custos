<!-- Painel (dashboard): indicadores e gráficos do projeto aberto. -->
<script>
  import { app } from "../lib/estado.svelte.js";
  import { moeda, num, data, dataCurta, pct } from "../lib/formato.js";
  import Barras from "../lib/graficos/Barras.svelte";
  import Pizza from "../lib/graficos/Pizza.svelte";
  import Semanal from "../lib/graficos/Semanal.svelte";
  import Gantt from "../lib/graficos/Gantt.svelte";
  import { COR_NATUREZA } from "../lib/graficos/cores.js";

  const p = $derived(app.estado.projeto);
  const r = $derived(app.estado.resultado);
  const s = $derived(r.resumo);

  const cartoes = $derived([
    ["Custo total de produção", moeda(s.total)],
    ["Preço de venda sugerido", moeda(s.preco)],
    ["Lucro líquido estimado", moeda(s.lucro)],
    ["Custo direto", moeda(s.direto)],
    ["Prazo", `${s.prazo_du} dias úteis`],
    ["Conclusão", data(s.data_fim)],
    ["Horas-homem / horas-máquina", `${num(s.hh, 0)} h / ${num(s.hm, 0)} h`],
    ["Pico de pessoas na fábrica", num(s.pico_pessoas, 0)],
  ]);

  const ex = $derived(r.execucao.resumo);
  const cartoesExec = $derived([
    ["% concluído", pct(ex.pct_fisico)],
    ["Tarefas bloqueadas / atrasadas", `${ex.bloqueadas} / ${ex.atrasadas}`],
    ["Pendências", num(ex.pendencias, 0)],
    ["Ferramentas em falta", num(ex.ferramentas_em_falta, 0)],
    ["IDC / IDP", `${ex.idc > 0 ? num(ex.idc, 2) : "–"} / ${ex.idp > 0 ? num(ex.idp, 2) : "–"}`],
    ["Custo real", moeda(ex.cr)],
  ]);
  const NAT = ["Material", "Mão de obra", "Equipamentos", "Terceiros", "Consumíveis"];
  const coresNat = NAT.map((n) => COR_NATUREZA[n]);
  const nat = $derived([
    { rotulo: "Material", valores: [s.custos.mat] },
    { rotulo: "Mão de obra", valores: [s.custos.mo] },
    { rotulo: "Equipamentos", valores: [s.custos.eq] },
    { rotulo: "Terceiros", valores: [s.custos.ter] },
    { rotulo: "Consumíveis", valores: [s.custos.con] },
    { rotulo: "Indiretos (CIF)", valores: [s.cif] },
    { rotulo: "Contingência", valores: [s.contingencia] },
  ]);
  const composicao = $derived([
    { rotulo: "Material", valor: s.custos.mat },
    { rotulo: "Mão de obra", valor: s.custos.mo },
    { rotulo: "Equipamentos", valor: s.custos.eq },
    { rotulo: "Terceiros", valor: s.custos.ter },
    { rotulo: "Consumíveis", valor: s.custos.con },
    { rotulo: "Indiretos e contingência", valor: s.cif + s.contingencia },
  ]);
  // etapas (sem sub-etapas) com custos por natureza
  const etapas = $derived(p.eap.map((e, i) => ({ e, c: r.eap[i] })).filter((x) => x.e.codigo && !x.c.sub));
  const porEtapa = $derived(etapas.map(({ e, c }) => ({
    rotulo: `${e.codigo} ${e.descricao}`,
    valores: [c.custos.mat, c.custos.mo, c.custos.eq, c.custos.ter, c.custos.con],
  })));
  const gantt = $derived(etapas.map(({ e, c }) => ({ rotulo: `${e.codigo} ${e.descricao}`, ini: c.ini, fim: c.fim, etapa: false,
    critico: c.critico, marco: c.marco, concluido: c.concluido })));
  const ordenar = (lista) => lista.filter((x) => x.valores[0] > 0.005).sort((a, b) => b.valores[0] - a.valores[0]);
  const mo = $derived(ordenar(p.mao_obra.map((m, i) => ({ rotulo: `${m.codigo} – ${m.funcao}`, valores: [r.mao_obra[i].valor] }))));
  const eqs = $derived(ordenar(p.equipamentos.map((m, i) => ({ rotulo: `${m.codigo} – ${m.nome}`, valores: [r.equipamentos[i].valor] }))));
  const categorias = $derived.by(() => {
    const m = new Map();
    p.materiais.forEach((x, i) => m.set(x.categoria || "Outros", (m.get(x.categoria || "Outros") ?? 0) + r.materiais[i].valor));
    const direto = p.servicos.reduce((a, x) => a + x.direto_mat, 0);
    if (direto > 0) m.set("Lançado direto nos serviços", direto);
    return [...m].map(([rotulo, valor]) => ({ rotulo, valor })).filter((x) => x.valor > 0).sort((a, b) => b.valor - a.valor);
  });
  const top10 = $derived(
    p.servicos.map((x, i) => ({ rotulo: `${x.codigo} ${x.descricao}`, valores: [r.servicos[i].total] }))
      .sort((a, b) => b.valores[0] - a.valores[0]).slice(0, 10).filter((x) => x.valores[0] > 0),
  );
  const semanas = $derived(r.semanas.map((w, i) => `S${i + 1}`));
  const titulosSemana = $derived(r.semanas.map((w) => dataCurta(w.inicio)));
</script>

<div class="tela rolar">
  <div class="cartoes">
    {#each cartoes as [t, v]}<div class="cartao painel"><span>{t}</span><strong>{v}</strong></div>{/each}
  </div>
  <div class="cartoes exec">
    {#each cartoesExec as [t, v]}<button class="cartao painel" onclick={() => (app.tela = t.startsWith("IDC") || t.startsWith("Custo") ? "acompanhamento" : t.startsWith("Ferr") ? "ferramentas" : t.startsWith("Pend") ? "prereq" : "tarefas")}><span>{t}</span><strong>{v}</strong></button>{/each}
  </div>
  <div class="grade-g">
    <section class="painel"><h3>Custo por natureza</h3><Barras itens={nat} /></section>
    <section class="painel"><h3>Composição do custo total</h3><Pizza itens={composicao} /></section>
    <section class="painel larga"><h3>Custo por etapa</h3>
      <Barras itens={porEtapa} series={NAT} cores={coresNat} empilhado /></section>
    <section class="painel larga"><h3>Cronograma das etapas</h3><Gantt linhas={gantt} /></section>
    <section class="painel"><h3>Mão de obra por profissional</h3><Barras itens={mo} /></section>
    <section class="painel"><h3>Custo por equipamento</h3><Barras itens={eqs} /></section>
    <section class="painel"><h3>Material por categoria</h3><Pizza itens={categorias} rosca /></section>
    <section class="painel"><h3>10 serviços mais caros</h3><Barras itens={top10} cores={["#f47230"]} /></section>
    <section class="painel"><h3>Custo direto por semana</h3>
      <Semanal rotulos={semanas} series={[{ nome: "Custo", valores: r.semanas.map((w) => w.total) }]} formato={(v) => moeda(v)} /></section>
    <section class="painel"><h3>Curva S — custo acumulado</h3>
      <Semanal tipo="linha" rotulos={semanas} series={[{ nome: "Acumulado", valores: r.semanas.map((w) => w.acumulado) }]} formato={(v) => moeda(v)} /></section>
    <section class="painel"><h3>Horas-homem por semana</h3>
      <Semanal rotulos={semanas} series={[{ nome: "HH", valores: r.semanas.map((w) => w.hh) }]} cores={["#f47230"]} /></section>
    <section class="painel"><h3>Custo acumulado por natureza</h3>
      <Semanal tipo="area" rotulos={semanas} cores={coresNat} formato={(v) => moeda(v)} series={[
        { nome: "Material", valores: r.semanas.map((w) => w.acumulado_por_natureza.mat) },
        { nome: "Mão de obra", valores: r.semanas.map((w) => w.acumulado_por_natureza.mo) },
        { nome: "Equipamentos", valores: r.semanas.map((w) => w.acumulado_por_natureza.eq) },
        { nome: "Terceiros", valores: r.semanas.map((w) => w.acumulado_por_natureza.ter) },
        { nome: "Consumíveis", valores: r.semanas.map((w) => w.acumulado_por_natureza.con) },
      ]} /></section>
  </div>
  {#if titulosSemana.length}<p class="dica">Semana S1 começa em {titulosSemana[0]}. Custos rateados pelos dias úteis de cada sub-etapa.</p>{/if}
</div>

<style>
  .cartoes { display: grid; grid-template-columns: repeat(4, 1fr); gap: 10px; }
  .cartao { padding: 10px 14px; display: flex; flex-direction: column; gap: 2px; }
  .cartoes.exec { grid-template-columns: repeat(6, 1fr); }
  .cartoes.exec .cartao { align-items: flex-start; border-color: var(--borda); }
  .cartoes.exec strong { font-size: 16px; }
  .cartao span { font-size: 11px; color: var(--texto-2); }
  .cartao strong { font-size: 19px; color: #1f3864; }
  .grade-g { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; }
  section { padding: 10px 12px; display: flex; flex-direction: column; gap: 8px; min-width: 0; }
  .larga { grid-column: span 1; }
  @media (min-width: 1700px) { .grade-g { grid-template-columns: 1fr 1fr 1fr; } }
</style>
