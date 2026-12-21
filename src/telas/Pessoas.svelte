<!--
  Pessoas, qualificações e EPIs:
  - Pessoas: equipe com função (define o custo-hora dos apontamentos);
  - Quem tem o quê: qualificações de cada pessoa com validade + matriz pessoa × qualificação;
  - Qualificações: catálogo (NRs, qualificação de soldador…) e onde são exigidas;
  - EPIs: catálogo e onde são exigidos.
-->
<script>
  import { app, T, comCalculo, opcoes, proximoCodigo } from "../lib/estado.svelte.js";
  import { data, moeda, num } from "../lib/formato.js";
  import Grade from "../lib/Grade.svelte";

  const p = $derived(app.estado.projeto);
  const ex = $derived(app.estado.resultado.execucao);
  let aba = $state("pessoas");
  let sel = $state(null);
  const ABAS = [["pessoas", "Pessoas"], ["quem", "Quem tem o quê"], ["qualificacoes", "Qualificações"], ["epis", "EPIs"]];

  const cfg = $derived({
    pessoas: {
      tabela: T.pessoas, linhas: comCalculo(p.pessoas, ex.pessoas),
      novo: () => ({ id: 0, ordem: 0, codigo: proximoCodigo(p.pessoas, "P", 2), nome: "", funcao: "", contato: "", obs: "" }),
      colunas: [
        { campo: "codigo", titulo: "Código", largura: 60 }, { campo: "nome", titulo: "Nome", largura: 220 },
        { campo: "funcao", titulo: "Função", largura: 220, tipo: "lista", opcoes: () => opcoes(p.mao_obra, "funcao") },
        { titulo: "Custo-hora", largura: 84, tipo: "moeda", valor: (l) => l._c.custo_hora },
        { campo: "contato", titulo: "Contato", largura: 140 },
        { titulo: "Tarefas como responsável", largura: 90, tipo: "inteiro", valor: (l) => l._c.tarefas_responsavel },
        { titulo: "Horas apontadas", largura: 80, tipo: "numero", casas: 1, valor: (l) => l._c.horas_apontadas },
        { titulo: "Custo apontado", largura: 96, tipo: "moeda0", valor: (l) => l._c.custo_apontado },
        { titulo: "Qualif. vencidas", largura: 70, tipo: "inteiro", valor: (l) => l._c.qualificacoes_vencidas,
          classe: (l) => (l._c.qualificacoes_vencidas ? "erro" : "") },
        { campo: "obs", titulo: "Observação", largura: 200 },
      ],
    },
    quem: {
      tabela: T.pessoa_qualificacoes, linhas: comCalculo(p.pessoa_qualificacoes, ex.pessoa_qualificacoes),
      novo: () => ({ id: 0, ordem: 0, pessoa: sel?.pessoa ?? "", qualificacao: "", valido_ate: null, obs: "" }),
      colunas: [
        { campo: "pessoa", titulo: "Pessoa", largura: 220, tipo: "lista", opcoes: () => opcoes(p.pessoas, "nome") },
        { campo: "qualificacao", titulo: "Qualificação", largura: 330, tipo: "lista", opcoes: () => opcoes(p.qualificacoes, "descricao") },
        { campo: "valido_ate", titulo: "Válida até (vazio = sem vencimento)", largura: 110, tipo: "data" },
        { titulo: "Situação", largura: 110, valor: (l) => l._c.situacao, classe: (l) => (l._c.situacao === "Válida" ? "" : "erro") },
        { campo: "obs", titulo: "Observação", largura: 220 },
      ],
    },
    qualificacoes: {
      tabela: T.qualificacoes, linhas: comCalculo(p.qualificacoes, ex.qualificacoes),
      novo: () => ({ id: 0, ordem: 0, codigo: proximoCodigo(p.qualificacoes, "Q", 2), descricao: "", validade_meses: 24, obs: "" }),
      colunas: [
        { campo: "codigo", titulo: "Código", largura: 60 }, { campo: "descricao", titulo: "Qualificação / treinamento", largura: 340 },
        { campo: "validade_meses", titulo: "Validade típica (meses)", largura: 80, tipo: "inteiro" },
        { titulo: "Pessoas com validade hoje", largura: 90, tipo: "inteiro", valor: (l) => l._c.pessoas_validas },
        { titulo: "Exigida em", largura: 320, valor: (l) => l._c.servicos.join(", ") },
        { campo: "obs", titulo: "Observação", largura: 200 },
      ],
    },
    epis: {
      tabela: T.epis, linhas: comCalculo(p.epis, ex.epis),
      novo: () => ({ id: 0, ordem: 0, codigo: proximoCodigo(p.epis, "EPI", 2), descricao: "", ca: "", obs: "" }),
      colunas: [
        { campo: "codigo", titulo: "Código", largura: 64 }, { campo: "descricao", titulo: "EPI", largura: 340 },
        { campo: "ca", titulo: "CA", largura: 90 },
        { titulo: "Exigido em", largura: 360, valor: (l) => l._c.servicos.join(", ") },
        { campo: "obs", titulo: "Observação", largura: 200 },
      ],
    },
  });
  const atual = $derived(cfg[aba]);

  // matriz pessoa × qualificação (validade mais longa de cada par)
  const matriz = $derived(p.pessoas.map((pe) => ({
    pe,
    q: p.qualificacoes.map((q) => {
      const regs = p.pessoa_qualificacoes.map((x, i) => ({ x, c: ex.pessoa_qualificacoes[i] }))
        .filter(({ x }) => x.pessoa === pe.codigo && x.qualificacao === q.codigo);
      if (!regs.length) return null;
      const melhor = regs.sort((a, b) => (b.x.valido_ate ?? "9999").localeCompare(a.x.valido_ate ?? "9999"))[0];
      return { ate: melhor.x.valido_ate, situacao: melhor.c.situacao };
    }),
  })));
</script>

<div class="tela">
  <div class="abas">{#each ABAS as [id, n]}<button class:ativa={aba === id} onclick={() => { aba = id; sel = null; }}>{n}</button>{/each}</div>
  <div class="cresce">
    {#key aba}
      <Grade tabela={atual.tabela} linhas={atual.linhas} colunas={atual.colunas} novo={atual.novo} bind:selecionado={sel} />
    {/key}
  </div>
  {#if aba === "quem"}
    <div class="painel mapa rolar">
      <h3>Matriz de qualificações (data de validade)</h3>
      <table>
        <thead><tr><th class="n">Pessoa</th>{#each p.qualificacoes as q}<th title={q.descricao}>{q.codigo}</th>{/each}</tr></thead>
        <tbody>
          {#each matriz as { pe, q } (pe.id)}
            <tr><td class="n"><b>{pe.codigo}</b> {pe.nome}</td>
              {#each q as c}
                <td class:valida={c?.situacao === "Válida"} class:vence={c?.situacao === "Vence em 30 dias"}
                    class:vencida={c?.situacao === "Vencida"}>{c ? (c.ate ? data(c.ate) : "sem venc.") : ""}</td>
              {/each}</tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
  <p class="dica">Um serviço que exige uma qualificação fica bloqueado se não houver pessoas suficientes com a
    qualificação válida até o fim planejado do serviço. Quais qualificações e EPIs cada serviço exige:
    Serviços e composições › aba Requisitos.</p>
</div>

<style>
  .cresce { flex: 3; }
  .mapa { flex: 2; padding: 8px 12px; min-height: 160px; }
  table { border-collapse: collapse; font-size: 11px; margin-top: 6px; }
  th { background: #e9edf2; padding: 4px 6px; position: sticky; top: 0; }
  td { border: 1px solid #edf0f3; text-align: center; padding: 3px 6px; min-width: 74px; }
  td.n, th.n { text-align: left; min-width: 220px; position: sticky; left: 0; background: #fff; }
  .valida { background: #e0f4ea; }
  .vence { background: #fff1cf; }
  .vencida { background: #f8cbad; color: #8d1f1f; font-weight: 700; }
  p { margin: 0; }
</style>
