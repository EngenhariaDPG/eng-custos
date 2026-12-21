<!-- Resumo do custo de produção, custo em lote e formação de preço. -->
<script>
  import { app } from "../lib/estado.svelte.js";
  import { moeda, pct, num, data } from "../lib/formato.js";

  const cfg = $derived(app.estado.projeto.config);
  const s = $derived(app.estado.resultado.resumo);
  const linhas = $derived([
    ["Materiais", s.custos.mat, "Composições + lançamentos diretos"],
    ["Consumíveis", s.custos.con, ""],
    ["Mão de obra direta", s.custos.mo, "HH × custo-hora de cada função"],
    ["Equipamentos e maquinário", s.custos.eq, "Horas-máquina × custo-hora"],
    ["Serviços de terceiros", s.custos.ter, ""],
  ]);
  const p100 = (v) => (s.total > 0 ? pct(v / s.total) : "");
</script>

<div class="tela rolar">
  <div class="linha topo">
    <div class="painel bloco">
      <h2>Custo de produção</h2>
      <table>
        <tbody>
          {#each linhas as [t, v, d]}<tr><td>{t}</td><td class="n">{moeda(v, 2)}</td><td class="n p">{p100(v)}</td><td class="d">{d}</td></tr>{/each}
          <tr class="sub"><td>Custo direto</td><td class="n">{moeda(s.direto, 2)}</td><td class="n p">{p100(s.direto)}</td><td></td></tr>
          <tr><td>Custos indiretos de fabricação (CIF)</td><td class="n">{moeda(s.cif, 2)}</td><td class="n p">{p100(s.cif)}</td>
            <td class="d">{pct(cfg.cif_pct)} sobre a mão de obra direta</td></tr>
          <tr><td>Contingência</td><td class="n">{moeda(s.contingencia, 2)}</td><td class="n p">{p100(s.contingencia)}</td>
            <td class="d">{pct(cfg.conting)} sobre o custo direto</td></tr>
          <tr class="total"><td>CUSTO TOTAL DE PRODUÇÃO</td><td class="n">{moeda(s.total, 2)}</td><td class="n p">100%</td><td></td></tr>
        </tbody>
      </table>
    </div>
    <div class="painel bloco">
      <h2>Lote e preço de venda</h2>
      <table>
        <tbody>
          <tr><td>Serviços não recorrentes</td><td class="n">{moeda(s.nao_recorrente, 2)}</td><td class="d">diluídos no lote</td></tr>
          <tr class="sub"><td>Custo unitário em lote de {num(cfg.n_lote, 0)} unidade(s)</td><td class="n">{moeda(s.custo_lote, 2)}</td><td></td></tr>
          <tr><td>Impostos sobre a venda</td><td class="n">{pct(cfg.impostos)}</td><td></td></tr>
          <tr><td>Margem líquida desejada</td><td class="n">{pct(cfg.margem)}</td><td></td></tr>
          <tr class="total"><td>PREÇO DE VENDA SUGERIDO</td><td class="n">{moeda(s.preco, 2)}</td><td class="d">custo ÷ (1 − impostos − margem)</td></tr>
          <tr><td>Lucro líquido estimado</td><td class="n">{moeda(s.lucro, 2)}</td><td></td></tr>
        </tbody>
      </table>
      <p class="dica">Impostos, margem, indiretos, contingência e lote são ajustados em Premissas.</p>
    </div>
  </div>
  <div class="painel bloco">
    <h2>Indicadores</h2>
    <div class="ind">
      <div><span>Horas-homem</span><b>{num(s.hh, 0)} h</b></div>
      <div><span>Horas-máquina</span><b>{num(s.hm, 0)} h</b></div>
      <div><span>Prazo</span><b>{s.prazo_du} dias úteis</b></div>
      <div><span>Conclusão</span><b>{data(s.data_fim)}</b></div>
      <div><span>Pico de pessoas</span><b>{s.pico_pessoas}</b></div>
      <div><span>Peso de materiais</span><b>{num(s.peso_total, 0)} kg</b></div>
      <div><span>Custo por kg</span><b>{moeda(s.custo_por_kg, 2)}</b></div>
      <div><span>Etapas / sub-etapas / serviços</span><b>{s.n_etapas} / {s.n_subs} / {s.n_servicos}</b></div>
    </div>
  </div>
</div>

<style>
  .topo > * { flex: 1; }
  .bloco { padding: 14px 16px; display: flex; flex-direction: column; gap: 10px; }
  table { border-collapse: collapse; width: 100%; }
  td { padding: 6px 8px; border-bottom: 1px solid #edf0f3; }
  td.n { text-align: right; white-space: nowrap; }
  td.p { color: var(--texto-2); width: 60px; }
  td.d { color: var(--texto-2); font-size: 12px; }
  tr.sub td { font-weight: 600; background: #eef3fa; }
  tr.total td { font-weight: 700; background: #fff3c4; font-size: 14px; }
  .ind { display: grid; grid-template-columns: repeat(4, 1fr); gap: 10px; }
  .ind div { display: flex; flex-direction: column; padding: 8px 10px; background: #f6f8fa; border-radius: 5px; }
  .ind span { font-size: 11px; color: var(--texto-2); }
  .ind b { font-size: 16px; color: #1f3864; }
  p { margin: 0; }
</style>
