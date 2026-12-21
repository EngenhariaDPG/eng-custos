<!--
  Relatórios prontos para imprimir ou salvar em PDF (como os "Relatórios visuais" do MS Project):
  resumo do projeto, tarefas críticas, atrasadas e bloqueadas, próximas duas semanas,
  custo por etapa, uso de recursos e compras a fazer. O botão "Imprimir" usa a impressão do sistema
  (no Windows dá para escolher "Microsoft Print to PDF").
-->
<script>
  import { app } from "../lib/estado.svelte.js";
  import { data, moeda, num, pct } from "../lib/formato.js";
  import { linhasDoCronograma, ms, iso, DIA } from "../lib/cronograma.js";

  const p = $derived(app.estado.projeto);
  const r = $derived(app.estado.resultado);
  const ex = $derived(r.execucao);
  const linhas = $derived(linhasDoCronograma(p, r));

  const RELATORIOS = [
    ["resumo", "Resumo do projeto"],
    ["criticas", "Tarefas críticas"],
    ["atrasadas", "Atrasadas, bloqueadas e pendências"],
    ["proximas", "Próximas 2 semanas"],
    ["custos", "Custo por etapa"],
    ["recursos", "Uso de recursos"],
    ["compras", "Compras a fazer"],
  ];
  let marcados = $state(new Set(RELATORIOS.map(([k]) => k)));
  const tem = (k) => marcados.has(k);
  function alternar(k) {
    const s = new Set(marcados);
    s.has(k) ? s.delete(k) : s.add(k);
    marcados = s;
  }

  const hoje = iso(Date.now());
  const em14 = iso(Date.now() + 14 * DIA);
  const etapas = $derived(linhas.filter((l) => !l.sub));
  const criticas = $derived(linhas.filter((l) => l.critico && !l.resumo));
  const proximas = $derived(linhas.filter((l) => !l.resumo && l.ini && l.fim && l.ini <= em14 && l.fim >= hoje && l.concluido < 1));

  // serviços com status/pendências (execução)
  const servicos = $derived(p.servicos.map((s, i) => ({ s, e: ex.servicos[i] ?? {} })));
  const problemas = $derived(servicos.filter(({ e }) => e.atrasado || e.status === "Bloqueado" || (e.pendencias?.length ?? 0) > 0));

  // compras: insumos com data de pedido até daqui a 30 dias e ainda não pedidos/contratados
  const compras = $derived.by(() => {
    const lim = iso(Date.now() + 30 * DIA);
    const lista = [];
    const junta = (cad, calc, tipo, pedido) =>
      cad.forEach((m, i) => {
        const c = calc[i];
        if (c?.pedir_ate && c.pedir_ate <= lim && !pedido(m) && c.valor > 0)
          lista.push({ tipo, codigo: m.codigo, descricao: m.descricao ?? m.servico, valor: c.valor, pedir: c.pedir_ate, necessario: c.necessario });
      });
    junta(p.materiais, r.materiais, "Material", (m) => !!m.pedido_em);
    junta(p.consumiveis, r.consumiveis, "Consumível", (m) => !!m.pedido_em);
    junta(p.terceiros, r.terceiros, "Terceiro", (m) => !!m.contratado);
    return lista.sort((a, b) => (a.pedir < b.pedir ? -1 : 1));
  });

  const nomeFuncao = (cod) => p.mao_obra.find((m) => m.codigo === cod)?.funcao ?? cod;
  const usos = $derived(r.uso_recursos.filter((u) => u.demanda.some((d) => d > 0)));
</script>

<div class="tela">
  <div class="painel barra-ferramentas nao-imprimir">
    <strong>Relatórios</strong>
    {#each RELATORIOS as [k, n]}
      <label><input type="checkbox" checked={tem(k)} onchange={() => alternar(k)} /> {n}</label>
    {/each}
    <span class="espaco"></span>
    <button class="primario pequeno" onclick={() => window.print()}>🖶 Imprimir / PDF</button>
  </div>

  <div class="painel cresce rolar folha-fundo">
    <div class="folha">
      <header>
        <div>
          <h1>{p.config.nome}</h1>
          <span>Relatório de cronograma e custos · emitido em {data(hoje)}</span>
        </div>
        <div class="marca">Eng Custos</div>
      </header>

      {#if tem("resumo")}
        <section>
          <h2>Resumo do projeto</h2>
          <div class="kpis">
            <div><span>Início</span><strong>{data(p.config.data_inicio)}</strong></div>
            <div><span>Término</span><strong>{data(r.resumo.data_fim)}</strong></div>
            <div><span>Prazo</span><strong>{r.resumo.prazo_du} d.u.</strong></div>
            <div><span>Custo total</span><strong>{moeda(r.resumo.total)}</strong></div>
            <div><span>Preço de venda</span><strong>{moeda(r.resumo.preco)}</strong></div>
            <div><span>HH</span><strong>{num(r.resumo.hh, 0)}</strong></div>
            <div><span>Avanço físico</span><strong>{pct(ex.resumo.pct_fisico, 0)}</strong></div>
            <div><span>Tarefas críticas</span><strong>{criticas.length}</strong></div>
            {#if ex.resumo.tem_base}
              <div><span>IDP / IDC</span><strong>{num(ex.resumo.idp, 2)} / {num(ex.resumo.idc, 2)}</strong></div>
              <div><span>Desvio de prazo</span><strong>{ex.resumo.desvio_prazo} d.u.</strong></div>
            {/if}
          </div>
          {#if p.eap.some((e) => e.data_limite)}
            <table>
              <thead><tr><th>Marco / prazo</th><th>Data-limite</th><th>Término previsto</th><th>Situação</th></tr></thead>
              <tbody>
                {#each linhas.filter((l) => l.registro.data_limite) as l}
                  <tr><td>{l.codigo} {l.nome}</td><td>{data(l.registro.data_limite)}</td><td>{data(l.fim)}</td>
                    <td class={l.fim > l.registro.data_limite ? "ruim" : "ok"}>{l.fim > l.registro.data_limite ? "Estoura o prazo" : "No prazo"}</td></tr>
                {/each}
              </tbody>
            </table>
          {/if}
        </section>
      {/if}

      {#if tem("criticas")}
        <section>
          <h2>Tarefas críticas ({criticas.length})</h2>
          <p class="obs">Qualquer atraso nestas tarefas atrasa o término do projeto.</p>
          <table>
            <thead><tr><th>Código</th><th>Tarefa</th><th>Início</th><th>Término</th><th class="n">Dur.</th><th>Predecessoras</th><th class="n">Custo</th></tr></thead>
            <tbody>
              {#each criticas as l}
                <tr><td>{l.codigo}</td><td>{l.nome}</td><td>{data(l.ini)}</td><td>{data(l.fim)}</td><td class="n">{l.dias}</td>
                  <td>{l.registro.predecessoras}</td><td class="n">{moeda(l.custo)}</td></tr>
              {/each}
            </tbody>
          </table>
        </section>
      {/if}

      {#if tem("atrasadas")}
        <section>
          <h2>Atrasadas, bloqueadas e pendências ({problemas.length})</h2>
          {#if problemas.length}
            <table>
              <thead><tr><th>Serviço</th><th>Descrição</th><th>Status</th><th>Fim plan.</th><th>Pendências</th></tr></thead>
              <tbody>
                {#each problemas as { s, e }}
                  <tr><td>{s.codigo}</td><td>{s.descricao}</td>
                    <td class={e.status === "Bloqueado" || e.atrasado ? "ruim" : ""}>{e.status}{e.atrasado ? " · atrasado" : ""}</td>
                    <td>{data(e.fim_plan)}</td>
                    <td class="pend">{(e.pendencias ?? []).map((x) => x.descricao).join("; ")}</td></tr>
                {/each}
              </tbody>
            </table>
          {:else}<p class="obs">Nenhuma tarefa atrasada, bloqueada ou com pendência.</p>{/if}
        </section>
      {/if}

      {#if tem("proximas")}
        <section>
          <h2>Próximas 2 semanas ({data(hoje)} a {data(em14)})</h2>
          {#if proximas.length}
            <table>
              <thead><tr><th>Código</th><th>Tarefa</th><th>Início</th><th>Término</th><th class="n">Folga</th><th class="n">% concl.</th></tr></thead>
              <tbody>
                {#each proximas as l}
                  <tr><td>{l.codigo}</td><td>{l.nome}</td><td>{data(l.ini)}</td><td>{data(l.fim)}</td>
                    <td class="n" class:ruim={l.critico}>{l.folga}</td><td class="n">{pct(l.concluido, 0)}</td></tr>
                {/each}
              </tbody>
            </table>
          {:else}<p class="obs">Nenhuma tarefa programada para as próximas duas semanas.</p>{/if}
        </section>
      {/if}

      {#if tem("custos")}
        <section>
          <h2>Custo por etapa</h2>
          <table>
            <thead><tr><th>Etapa</th><th>Início</th><th>Término</th><th class="n">Material</th><th class="n">Consum.</th>
              <th class="n">Mão de obra</th><th class="n">Equip.</th><th class="n">Terceiros</th><th class="n">Total</th></tr></thead>
            <tbody>
              {#each etapas as l}
                {@const c = r.eap[p.eap.findIndex((e) => e.codigo === l.codigo)]?.custos ?? {}}
                <tr><td>{l.codigo} {l.nome}</td><td>{data(l.ini)}</td><td>{data(l.fim)}</td>
                  <td class="n">{moeda(c.mat)}</td><td class="n">{moeda(c.con)}</td><td class="n">{moeda(c.mo)}</td>
                  <td class="n">{moeda(c.eq)}</td><td class="n">{moeda(c.ter)}</td><td class="n"><strong>{moeda(l.custo)}</strong></td></tr>
              {/each}
              <tr class="total"><td colspan="3">Custo direto</td><td class="n">{moeda(r.resumo.custos.mat)}</td><td class="n">{moeda(r.resumo.custos.con)}</td>
                <td class="n">{moeda(r.resumo.custos.mo)}</td><td class="n">{moeda(r.resumo.custos.eq)}</td><td class="n">{moeda(r.resumo.custos.ter)}</td>
                <td class="n">{moeda(r.resumo.direto)}</td></tr>
            </tbody>
          </table>
        </section>
      {/if}

      {#if tem("recursos")}
        <section>
          <h2>Uso de recursos</h2>
          <table>
            <thead><tr><th>Função</th><th class="n">Pessoas</th><th class="n">HH</th><th class="n">Pico de ocupação</th><th class="n">Semanas superalocadas</th></tr></thead>
            <tbody>
              {#each usos as u}
                <tr><td>{u.codigo} {nomeFuncao(u.codigo)}</td><td class="n">{u.pessoas || "—"}</td>
                  <td class="n">{num(u.demanda.reduce((a, b) => a + b, 0), 0)}</td>
                  <td class="n" class:ruim={u.pico_ocupacao > 1}>{u.pessoas ? pct(u.pico_ocupacao, 0) : "—"}</td>
                  <td class="n" class:ruim={u.semanas_superalocadas > 0}>{u.pessoas ? u.semanas_superalocadas : "—"}</td></tr>
              {/each}
            </tbody>
          </table>
        </section>
      {/if}

      {#if tem("compras")}
        <section>
          <h2>Compras e contratações dos próximos 30 dias ({compras.length})</h2>
          {#if compras.length}
            <table>
              <thead><tr><th>Tipo</th><th>Código</th><th>Descrição</th><th>Pedir até</th><th>Necessário em</th><th class="n">Valor</th></tr></thead>
              <tbody>
                {#each compras as c}
                  <tr><td>{c.tipo}</td><td>{c.codigo}</td><td>{c.descricao}</td>
                    <td class:ruim={c.pedir < hoje}>{data(c.pedir)}</td><td>{data(c.necessario)}</td><td class="n">{moeda(c.valor)}</td></tr>
                {/each}
              </tbody>
            </table>
          {:else}<p class="obs">Nada a pedir nos próximos 30 dias.</p>{/if}
        </section>
      {/if}
    </div>
  </div>
</div>

<style>
  label { display: inline-flex; gap: 4px; align-items: center; font-size: 12px; }
  .folha-fundo { background: #dfe3e9; padding: 18px; }
  .folha { background: #fff; max-width: 1050px; margin: 0 auto; padding: 28px 34px; box-shadow: 0 2px 10px #0002; }
  header { display: flex; justify-content: space-between; align-items: flex-end; border-bottom: 3px solid var(--destaque);
    padding-bottom: 8px; margin-bottom: 16px; }
  header h1 { font-size: 20px; }
  header span { color: var(--texto-2); font-size: 12px; }
  .marca { font-weight: 700; color: var(--destaque); }
  section { margin-bottom: 20px; break-inside: avoid-page; }
  section h2 { font-size: 14px; margin-bottom: 6px; color: #1d2430; border-left: 4px solid var(--destaque); padding-left: 8px; }
  .obs { color: var(--texto-2); font-size: 12px; margin: 2px 0 6px; }
  .kpis { display: grid; grid-template-columns: repeat(5, 1fr); gap: 8px; margin-bottom: 10px; }
  .kpis div { border: 1px solid var(--borda); border-radius: 5px; padding: 6px 8px; }
  .kpis span { display: block; font-size: 10.5px; color: var(--texto-2); }
  .kpis strong { font-size: 14px; }
  table { width: 100%; border-collapse: collapse; font-size: 11.5px; }
  th { text-align: left; background: #f2f4f7; padding: 4px 6px; font-weight: 600; border-bottom: 1px solid var(--borda-forte); }
  td { padding: 3px 6px; border-bottom: 1px solid #eceff3; vertical-align: top; }
  .n { text-align: right; white-space: nowrap; }
  .pend { font-size: 11px; color: #8d4b00; }
  tr.total td { font-weight: 700; border-top: 2px solid var(--borda-forte); }

  /* impressão: só a folha, sem menus */
  @media print {
    :global(header), :global(nav), .nao-imprimir { display: none !important; }
    :global(.janela header) { display: none !important; }
    .folha-fundo { background: none; padding: 0; overflow: visible; }
    .folha { box-shadow: none; padding: 0; max-width: none; }
    .folha header { display: flex !important; }
    :global(html), :global(body), :global(#app), :global(.janela), :global(.corpo), :global(main), :global(.tela) {
      height: auto !important; overflow: visible !important; display: block !important; }
    .painel { border: none; }
  }
</style>
