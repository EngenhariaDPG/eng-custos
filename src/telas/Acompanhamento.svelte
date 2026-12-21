<!--
  Planejado x realizado (valor agregado).
  ONT = orçamento no término (linha de base) · VP = planejado até hoje · VA = agregado (% concluído × ONT)
  CR = custo real (apontamentos) · IDC = VA/CR · IDP = VA/VP · ENT = estimativa no término.
  Valores sobre o custo direto dos serviços (sem indiretos e contingência).
-->
<script>
  import { app, salvarLinhaBase, limparLinhaBase } from "../lib/estado.svelte.js";
  import { moeda, num, pct, data, dataCurta } from "../lib/formato.js";
  import Semanal from "../lib/graficos/Semanal.svelte";

  const p = $derived(app.estado.projeto);
  const r = $derived(app.estado.resultado);
  const ex = $derived(r.execucao);
  const s = $derived(ex.resumo);
  const idx = (v) => (v > 0 ? num(v, 2) : "–");
  const cor = (v) => (v <= 0 ? "" : v >= 1 ? "ok" : v >= 0.9 ? "alerta" : "ruim");

  const linhas = $derived(p.servicos.map((sv, i) => ({ sv, c: r.servicos[i], x: ex.servicos[i] })));
  const rotulos = $derived(ex.semanas.map((w) => dataCurta(w.inicio)));
</script>

<div class="tela rolar">
  <div class="painel base">
    {#if p.config.linha_base_em}
      <span>Linha de base salva em <b>{data(p.config.linha_base_em)}</b>. As comparações usam o planejamento congelado nessa data.</span>
      <button onclick={salvarLinhaBase}>Atualizar linha de base</button>
      <button class="perigo" onclick={limparLinhaBase}>Remover</button>
    {:else}
      <span class="alerta">Sem linha de base.</span>
      <span>Salve a linha de base quando o planejamento estiver aprovado, antes de começar a execução. Sem ela, o app compara com o planejamento atual.</span>
      <button class="primario" onclick={salvarLinhaBase}>Salvar linha de base</button>
    {/if}
  </div>

  <div class="kpis">
    <div class="painel"><span>% concluído (físico)</span><b>{pct(s.pct_fisico)}</b></div>
    <div class="painel"><span>Orçamento no término (ONT)</span><b>{moeda(s.ont)}</b></div>
    <div class="painel"><span>Valor planejado até hoje (VP)</span><b>{moeda(s.vp)}</b></div>
    <div class="painel"><span>Valor agregado (VA)</span><b>{moeda(s.va)}</b></div>
    <div class="painel"><span>Custo real (CR)</span><b>{moeda(s.cr)}</b></div>
    <div class="painel"><span>IDC — desempenho de custo</span><b class={cor(s.idc)}>{idx(s.idc)}</b><small>acima de 1 = gastando menos que o previsto</small></div>
    <div class="painel"><span>IDP — desempenho de prazo</span><b class={cor(s.idp)}>{idx(s.idp)}</b><small>acima de 1 = adiantado</small></div>
    <div class="painel"><span>Estimativa no término (ENT)</span><b>{moeda(s.ent)}</b><small>CR + (ONT − VA) ÷ IDC</small></div>
    <div class="painel"><span>Desvio de prazo do projeto</span><b class:ruim={s.desvio_prazo > 0}>{s.desvio_prazo} d.u.</b><small>fim atual x linha de base</small></div>
    <div class="painel"><span>Horas reais / planejadas</span><b>{num(s.horas_reais, 0)} / {num(r.resumo.hh, 0)} h</b></div>
  </div>

  <div class="painel graf">
    <h3>Curva S — planejado (VP) x custo real (CR) acumulados</h3>
    <Semanal tipo="linha" {rotulos} formato={(v) => moeda(v)} altura={230} cores={["#257de0", "#f47230"]}
             series={[{ nome: "Planejado (VP)", valores: ex.semanas.map((w) => w.vp_acum) },
                      { nome: "Custo real (CR)", valores: ex.semanas.map((w) => w.cr_acum) }]} />
  </div>

  <div class="painel">
    <div class="barra-ferramentas"><h3>Por serviço</h3><span class="dica">Hoje: {data(s.hoje)}</span></div>
    <div class="rolar tab">
      <table>
        <thead><tr><th>Serviço</th><th>Situação</th><th>%</th><th>ONT</th><th>VP</th><th>VA</th><th>CR</th><th>IDC</th>
          <th>Fim (base)</th><th>Fim (atual)</th><th>Desvio</th><th>HH plan.</th><th>Horas reais</th></tr></thead>
        <tbody>
          {#each linhas as { sv, c, x } (sv.id)}
            <tr>
              <td class="t"><b>{sv.codigo}</b> {sv.descricao}</td><td>{x.status}{x.atrasado ? " · atrasada" : ""}</td>
              <td class="n">{pct(sv.pct, 0)}</td><td class="n">{moeda(x.ont)}</td><td class="n">{moeda(x.vp)}</td>
              <td class="n">{moeda(x.va)}</td><td class="n">{moeda(x.custo_real)}</td>
              <td class="n {cor(x.custo_real > 0 ? x.va / x.custo_real : 0)}">{x.custo_real > 0 ? num(x.va / x.custo_real, 2) : "–"}</td>
              <td>{data(x.base_fim)}</td><td>{data(x.fim_plan)}</td>
              <td class="n" class:ruim={x.desvio_prazo > 0}>{x.desvio_prazo || ""}</td>
              <td class="n">{num(c.hh, 0)}</td><td class="n">{num(x.horas_reais, 0)}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  </div>
</div>

<style>
  .base { padding: 10px 14px; display: flex; gap: 12px; align-items: center; flex-wrap: wrap; }
  .kpis { display: grid; grid-template-columns: repeat(5, 1fr); gap: 8px; }
  .kpis > div { padding: 8px 12px; display: flex; flex-direction: column; }
  .kpis span { font-size: 11px; color: var(--texto-2); }
  .kpis b { font-size: 18px; color: #1f3864; }
  .kpis small { font-size: 10px; color: var(--texto-2); }
  .graf { padding: 10px 12px; }
  .tab { max-height: 420px; }
  table { border-collapse: collapse; width: 100%; font-size: 12px; }
  th { background: #e9edf2; text-align: left; padding: 6px 8px; position: sticky; top: 0; }
  td { padding: 4px 8px; border-bottom: 1px solid #edf0f3; white-space: nowrap; }
  td.t { white-space: normal; min-width: 260px; }
  td.n { text-align: right; }
</style>
