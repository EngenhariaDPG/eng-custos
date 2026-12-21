<!--
  Pré-requisitos: em cima, todas as pendências que bloqueiam tarefas (manuais e detectadas pelo app);
  embaixo, o cadastro dos pré-requisitos manuais (documentos, aprovações, liberações de área…).
-->
<script>
  import { app, T, TIPOS_PRE_REQ, comCalculo, opcoes, hojeIso, salvarRegistro } from "../lib/estado.svelte.js";
  import { data } from "../lib/formato.js";
  import Grade from "../lib/Grade.svelte";

  const p = $derived(app.estado.projeto);
  const ex = $derived(app.estado.resultado.execucao);
  let fTipo = $state("");
  let sel = $state(null);

  const pendencias = $derived(p.servicos.flatMap((s, i) =>
    ex.servicos[i].pendencias.map((pd) => ({ servico: s.codigo, desc: s.descricao, ...pd }))));
  const tipos = $derived([...new Set(pendencias.map((x) => x.tipo.split(" (")[0]))]);
  const filtradas = $derived(pendencias.filter((x) => !fTipo || x.tipo.startsWith(fTipo))
    .sort((a, b) => (a.prazo ?? "9").localeCompare(b.prazo ?? "9")));
  const hoje = hojeIso();

  const linhas = $derived(comCalculo(p.pre_requisitos, ex.pre_requisitos));
  const colunas = [
    { campo: "servico", titulo: "Serviço", largura: 200, tipo: "lista", opcoes: () => opcoes(p.servicos, "descricao") },
    { campo: "tipo", titulo: "Tipo", largura: 120, tipo: "lista", opcoes: TIPOS_PRE_REQ },
    { campo: "descricao", titulo: "Descrição", largura: 330 },
    { campo: "responsavel", titulo: "Responsável", largura: 160, tipo: "lista", opcoes: () => opcoes(p.pessoas, "nome") },
    { campo: "prazo", titulo: "Prazo (vazio = início do serviço)", largura: 96, tipo: "data" },
    { titulo: "Prazo efetivo", largura: 86, tipo: "data", valor: (l) => l._c.prazo, classe: (l) => (l._c.atrasado ? "erro" : "") },
    { campo: "atendido", titulo: "Atendido", largura: 60, tipo: "bool" },
    { campo: "atendido_em", titulo: "Atendido em", largura: 90, tipo: "data" },
    { campo: "obs", titulo: "Observação", largura: 200 },
  ];
  const novo = () => ({ id: 0, ordem: 0, servico: sel?.servico ?? p.servicos[0]?.codigo ?? "", tipo: "Documento",
    descricao: "", responsavel: "", prazo: null, atendido: false, atendido_em: null, obs: "" });

  // marcar como atendido direto da lista de pendências (só para as manuais)
  async function atender(pd) {
    const pr = p.pre_requisitos.find((x) => x.servico === pd.servico && x.descricao === pd.descricao && !x.atendido);
    if (pr) await salvarRegistro(T.pre_requisitos, { ...pr, atendido: true, atendido_em: hojeIso() });
  }
</script>

<div class="tela">
  <div class="painel pend">
    <div class="barra-ferramentas">
      <h3>Pendências que bloqueiam tarefas ({pendencias.length})</h3>
      <select bind:value={fTipo}><option value="">Todos os tipos</option>{#each tipos as t}<option>{t}</option>{/each}</select>
      <span class="espaco"></span>
      <span class="dica">Material: marque "recebido" em Compras · Terceiro: "contratado" em Compras ·
        Qualificação: Pessoas · Ferramenta: Ferramentas</span>
    </div>
    <div class="rolar corpo">
      <table>
        <thead><tr><th>Prazo</th><th>Serviço</th><th>Tipo</th><th>Pendência</th><th>Origem</th><th></th></tr></thead>
        <tbody>
          {#each filtradas as pd}
            <tr>
              <td class:ruim={pd.prazo && pd.prazo < hoje}>{data(pd.prazo)}</td>
              <td><b>{pd.servico}</b> {pd.desc}</td><td>{pd.tipo}</td><td class="t">{pd.descricao}</td>
              <td>{pd.manual ? "cadastrado" : "automático"}</td>
              <td>{#if pd.manual}<button class="pequeno" onclick={() => atender(pd)}>Atendido</button>{/if}</td>
            </tr>
          {:else}<tr><td colspan="6" class="ok vazio">Nenhuma pendência: todas as tarefas estão liberadas.</td></tr>{/each}
        </tbody>
      </table>
    </div>
  </div>
  <div class="cresce">
    <Grade tabela={T.pre_requisitos} {linhas} {colunas} {novo} bind:selecionado={sel} titulo="Pré-requisitos cadastrados"
           vazio="Nenhum pré-requisito cadastrado." />
  </div>
</div>

<style>
  .pend { flex: 1; min-height: 0; display: flex; flex-direction: column; }
  .corpo { flex: 1; min-height: 0; }
  .cresce { flex: 1; }
  table { border-collapse: collapse; width: 100%; font-size: 12px; }
  th { background: #e9edf2; text-align: left; padding: 6px 8px; position: sticky; top: 0; }
  td { padding: 4px 8px; border-bottom: 1px solid #edf0f3; white-space: nowrap; }
  td.t { white-space: normal; }
  .vazio { padding: 16px; text-align: center; }
  select { border: 1px solid var(--borda-forte); border-radius: 4px; padding: 3px 5px; }
</style>
