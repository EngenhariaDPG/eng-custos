<!--
  Ferramentas e instrumentos: cadastro (quantidade disponível, calibração) e mapa semanal de demanda.
  Vermelho = semana em que as tarefas programadas precisam de mais unidades do que a empresa tem.
-->
<script>
  import { app, T, TIPOS_FERRAMENTA, comCalculo, proximoCodigo } from "../lib/estado.svelte.js";
  import { dataCurta } from "../lib/formato.js";
  import Grade from "../lib/Grade.svelte";

  const p = $derived(app.estado.projeto);
  const r = $derived(app.estado.resultado);
  const ex = $derived(r.execucao);
  let sel = $state(null);

  const linhas = $derived(comCalculo(p.ferramentas, ex.ferramentas));
  const colunas = [
    { campo: "codigo", titulo: "Código", largura: 64 },
    { campo: "descricao", titulo: "Descrição", largura: 280 },
    { campo: "tipo", titulo: "Tipo", largura: 150, tipo: "lista", opcoes: TIPOS_FERRAMENTA },
    { campo: "quantidade", titulo: "Qtd disponível", largura: 70, tipo: "inteiro" },
    { campo: "calibracao_ate", titulo: "Calibração válida até", largura: 96, tipo: "data" },
    { titulo: "Demanda máx. simultânea", largura: 80, tipo: "numero", casas: 0, valor: (l) => l._c.demanda_max,
      classe: (l) => (l._c.demanda_max > l.quantidade ? "erro" : "") },
    { titulo: "Semanas em falta", largura: 70, tipo: "inteiro", valor: (l) => l._c.semanas_em_falta.length,
      classe: (l) => (l._c.semanas_em_falta.length ? "erro" : "") },
    { titulo: "Calibração", largura: 90, valor: (l) => (l._c.calibracao_vencida ? "vence antes do uso" : ""),
      classe: () => "erro" },
    { titulo: "Usada em", largura: 260, valor: (l) => l._c.servicos.join(", ") },
    { campo: "obs", titulo: "Observação", largura: 200 },
  ];
  const novo = () => ({ id: 0, ordem: 0, codigo: proximoCodigo(p.ferramentas, "F"), descricao: "", tipo: "Ferramenta manual",
    quantidade: 1, calibracao_ate: null, obs: "" });
  const semanas = $derived(r.semanas.map((w) => dataCurta(w.inicio)));
  const usadas = $derived(linhas.filter((l) => l._c.demanda_max > 0));
</script>

<div class="tela">
  <div class="cresce">
    <Grade tabela={T.ferramentas} {linhas} {colunas} {novo} bind:selecionado={sel} titulo="Ferramentas e instrumentos">
      {#snippet ferramentas()}<span class="dica">Quais ferramentas cada serviço usa: Serviços e composições › aba Requisitos.</span>{/snippet}
    </Grade>
  </div>
  <div class="painel mapa rolar">
    <h3>Demanda semanal (unidades em uso ao mesmo tempo ÷ disponíveis)</h3>
    <table>
      <thead><tr><th class="n">Ferramenta</th>{#each semanas as s}<th>{s}</th>{/each}</tr></thead>
      <tbody>
        {#each usadas as l (l.id)}
          <tr>
            <td class="n"><b>{l.codigo}</b> {l.descricao} <span class="dica">({l.quantidade})</span></td>
            {#each l._c.demanda as d}
              <td class:falta={d > l.quantidade} class:uso={d > 0 && d <= l.quantidade}>{d > 0 ? d : ""}</td>
            {/each}
          </tr>
        {:else}<tr><td class="vazio">Nenhuma ferramenta ligada aos serviços.</td></tr>{/each}
      </tbody>
    </table>
  </div>
</div>

<style>
  .cresce { flex: 3; }
  .mapa { flex: 2; padding: 8px 12px; min-height: 160px; }
  table { border-collapse: collapse; font-size: 11px; margin-top: 6px; }
  th { background: #e9edf2; padding: 4px; position: sticky; top: 0; font-weight: 600; }
  td { border: 1px solid #edf0f3; text-align: center; min-width: 38px; padding: 3px; }
  td.n, th.n { text-align: left; min-width: 280px; white-space: nowrap; position: sticky; left: 0; background: #fff; }
  td.uso { background: #dcebfd; }
  td.falta { background: #f8cbad; color: #8d1f1f; font-weight: 700; }
  .vazio { padding: 12px; color: var(--texto-2); }
</style>
