<!--
  Serviços e composições.
  Esquerda: árvore da EAP (filtra os serviços). Centro: serviços. Embaixo: insumos do serviço selecionado.
-->
<script>
  import { app, T, TIPOS, TIPOS_REQUISITO, TIPOS_PRE_REQ, comCalculo, opcoes, hojeIso } from "../lib/estado.svelte.js";
  import { moeda } from "../lib/formato.js";
  import Grade from "../lib/Grade.svelte";

  const p = $derived(app.estado.projeto);
  const r = $derived(app.estado.resultado);
  let filtro = $state("");              // código da EAP escolhido na árvore ("" = todos)
  let servSel = $state(null);           // serviço selecionado
  let compSel = $state(null);
  let reqSel = $state(null);
  let preSel = $state(null);
  let aptSel = $state(null);
  // abas do painel inferior do serviço selecionado
  let aba = $state("insumos");
  const ABAS = [["insumos", "Insumos (custo)"], ["requisitos", "Ferramentas, qualificações e EPIs"],
                ["prereq", "Pré-requisitos"], ["apontamentos", "Apontamentos"]];

  const etapaDe = (c) => String(c ?? "").split(".")[0];
  const arvore = $derived(comCalculo(p.eap, r.eap).filter((e) => e.codigo));
  const servicos = $derived(comCalculo(p.servicos, r.servicos).filter((s) =>
    !filtro || s.sub === filtro || (!filtro.includes(".") && etapaDe(s.sub) === filtro)));
  // serviço selecionado sempre com os dados mais recentes
  const servAtual = $derived(servSel ? p.servicos.find((s) => s.id === servSel.id) : null);
  const composicoes = $derived(comCalculo(p.composicoes, r.composicoes).filter((c) => servAtual && c.servico === servAtual.codigo));
  const calcServ = $derived(servAtual ? r.servicos[p.servicos.findIndex((s) => s.id === servAtual.id)] : null);

  const codigosEap = $derived(p.eap.map((e) => e.codigo).filter(Boolean));

  // ---- requisitos (ferramentas, qualificações, EPIs) do serviço ----
  const catReq = $derived({
    "Ferramenta": p.ferramentas.map((x) => ({ codigo: x.codigo, desc: x.descricao })),
    "Qualificação": p.qualificacoes.map((x) => ({ codigo: x.codigo, desc: x.descricao })),
    "EPI": p.epis.map((x) => ({ codigo: x.codigo, desc: x.descricao })),
  });
  const requisitos = $derived(comCalculo(p.requisitos, []).filter((x) => servAtual && x.servico === servAtual.codigo));
  const colReq = [
    { campo: "tipo", titulo: "Tipo", largura: 120, tipo: "lista", opcoes: TIPOS_REQUISITO },
    { campo: "codigo", titulo: "Item", largura: 330, tipo: "lista",
      opcoes: (l) => [{ valor: "", rotulo: "" }, ...(catReq[l.tipo] ?? []).map((x) => ({ valor: x.codigo, rotulo: `${x.codigo} – ${x.desc}` }))] },
    { campo: "quantidade", titulo: "Quantidade", largura: 80, tipo: "numero", casas: 0,
      dica: "Ferramenta: unidades em uso ao mesmo tempo · Qualificação: pessoas qualificadas necessárias · EPI: por pessoa" },
    { campo: "obs", titulo: "Observação", largura: 260 },
  ];
  const novoReq = () => ({ id: 0, ordem: 0, servico: servAtual?.codigo ?? "", tipo: reqSel?.tipo ?? "Ferramenta", codigo: "", quantidade: 1, obs: "" });

  // ---- pré-requisitos manuais do serviço ----
  const preReqs = $derived(comCalculo(p.pre_requisitos, r.execucao.pre_requisitos).filter((x) => servAtual && x.servico === servAtual.codigo));
  const colPre = [
    { campo: "tipo", titulo: "Tipo", largura: 120, tipo: "lista", opcoes: TIPOS_PRE_REQ },
    { campo: "descricao", titulo: "Descrição", largura: 320 },
    { campo: "responsavel", titulo: "Responsável", largura: 160, tipo: "lista", opcoes: () => opcoes(p.pessoas, "nome") },
    { campo: "prazo", titulo: "Prazo", largura: 90, tipo: "data" },
    { titulo: "Prazo efetivo", largura: 86, tipo: "data", valor: (l) => l._c.prazo },
    { campo: "atendido", titulo: "Atendido", largura: 60, tipo: "bool" },
    { campo: "atendido_em", titulo: "Atendido em", largura: 90, tipo: "data" },
  ];
  const novoPre = () => ({ id: 0, ordem: 0, servico: servAtual?.codigo ?? "", tipo: "Documento", descricao: "", responsavel: "",
    prazo: null, atendido: false, atendido_em: null, obs: "" });

  // ---- apontamentos do serviço ----
  const aponts = $derived(comCalculo(p.apontamentos, r.execucao.apontamentos).filter((x) => servAtual && x.servico === servAtual.codigo));
  const recursos = (tipo) => ({ "Mão de obra": opcoes(p.pessoas, "nome"), "Equipamento": opcoes(p.equipamentos, "nome"),
    "Material": opcoes(p.materiais, "descricao"), "Consumível": opcoes(p.consumiveis, "descricao"),
    "Terceiro": opcoes(p.terceiros, "servico") })[tipo] ?? [];
  const colApt = [
    { campo: "data", titulo: "Data", largura: 90, tipo: "data" },
    { campo: "tipo", titulo: "Tipo", largura: 110, tipo: "lista", opcoes: TIPOS },
    { campo: "recurso", titulo: "Pessoa / equipamento / insumo", largura: 230, tipo: "lista", opcoes: (l) => recursos(l.tipo) },
    { campo: "descricao", titulo: "Descrição", largura: 200 },
    { campo: "quantidade", titulo: "Horas ou qtd", largura: 76, tipo: "numero" },
    { campo: "valor", titulo: "Valor digitado", largura: 90, tipo: "moeda" },
    { titulo: "Valor considerado", largura: 96, tipo: "moeda", valor: (l) => l._c.valor },
  ];
  const novoApt = () => ({ id: 0, ordem: 0, data: hojeIso(), servico: servAtual?.codigo ?? "", tipo: "Mão de obra", recurso: "",
    descricao: "", quantidade: 0, valor: 0, obs: "" });

  function novoServico() {
    const sub = filtro || servAtual?.sub || p.eap.find((e) => e.codigo.includes("."))?.codigo || codigosEap[0] || "";
    const etapa = etapaDe(sub).replace(/\D/g, "").padStart(2, "0");
    const seq = p.servicos.map((s) => s.codigo.match(new RegExp(`^S${etapa}(\\d{2})$`))).filter(Boolean).map((m) => Number(m[1]));
    let n = Math.max(0, ...seq) + 1;
    let codigo = `S${etapa}${String(n).padStart(2, "0")}`;
    while (p.servicos.some((s) => s.codigo === codigo)) codigo = `S${etapa}${String(++n).padStart(2, "0")}`;
    return { id: 0, ordem: 0, codigo, sub, descricao: "Novo serviço", un: "un", qtd: "1", nao_recorrente: false,
      direto_mat: 0, direto_con: 0, direto_mo: 0, direto_eq: 0, direto_ter: 0, obs: "" };
  }

  function novaComposicao() {
    return { id: 0, ordem: 0, servico: servAtual?.codigo ?? "", tipo: compSel?.tipo ?? "Material", insumo: "", coef: "1", obs: "" };
  }

  // opções de código conforme o tipo do insumo
  const cadastro = $derived({
    "Material": p.materiais.map((x) => ({ valor: x.codigo, rotulo: `${x.codigo} – ${x.descricao}` })),
    "Consumível": p.consumiveis.map((x) => ({ valor: x.codigo, rotulo: `${x.codigo} – ${x.descricao}` })),
    "Mão de obra": p.mao_obra.map((x) => ({ valor: x.codigo, rotulo: `${x.codigo} – ${x.funcao}` })),
    "Equipamento": p.equipamentos.map((x) => ({ valor: x.codigo, rotulo: `${x.codigo} – ${x.nome}` })),
    "Terceiro": p.terceiros.map((x) => ({ valor: x.codigo, rotulo: `${x.codigo} – ${x.servico}` })),
  });

  const colServ = [
    { campo: "codigo", titulo: "Código", largura: 70 },
    { campo: "sub", titulo: "Sub-etapa", largura: 80, tipo: "lista", opcoes: () => codigosEap },
    { campo: "descricao", titulo: "Descrição", largura: 300 },
    { campo: "un", titulo: "Un", largura: 44 },
    { campo: "qtd", titulo: "Quantidade (expressão)", largura: 120, tipo: "expr", dica: "Número ou expressão com parâmetros, ex.: N_Torre*2" },
    { titulo: "Qtd", largura: 60, tipo: "numero", valor: (l) => l._c.qtd },
    { campo: "nao_recorrente", titulo: "Não recorr.", largura: 50, tipo: "bool", dica: "Feito uma vez por projeto: diluído no lote" },
    { titulo: "Material", largura: 90, tipo: "moeda0", valor: (l) => l._c.custos?.mat },
    { titulo: "Consumíveis", largura: 84, tipo: "moeda0", valor: (l) => l._c.custos?.con },
    { titulo: "Mão de obra", largura: 90, tipo: "moeda0", valor: (l) => l._c.custos?.mo },
    { titulo: "Equipamentos", largura: 88, tipo: "moeda0", valor: (l) => l._c.custos?.eq },
    { titulo: "Terceiros", largura: 84, tipo: "moeda0", valor: (l) => l._c.custos?.ter },
    { titulo: "Total", largura: 96, tipo: "moeda0", valor: (l) => l._c.total },
    { titulo: "Custo unit.", largura: 90, tipo: "moeda", valor: (l) => l._c.unitario },
    { titulo: "HH", largura: 54, tipo: "numero", casas: 1, valor: (l) => l._c.hh },
    { titulo: "Horas-máq.", largura: 58, tipo: "numero", casas: 1, valor: (l) => l._c.hm },
    { campo: "direto_mat", titulo: "Direto: material", largura: 86, tipo: "moeda" },
    { campo: "direto_con", titulo: "Direto: consumíveis", largura: 86, tipo: "moeda" },
    { campo: "direto_mo", titulo: "Direto: mão de obra", largura: 86, tipo: "moeda" },
    { campo: "direto_eq", titulo: "Direto: equipamentos", largura: 86, tipo: "moeda" },
    { campo: "direto_ter", titulo: "Direto: terceiros", largura: 86, tipo: "moeda" },
    { campo: "obs", titulo: "Observação", largura: 200 },
  ];

  const colComp = [
    { campo: "tipo", titulo: "Tipo", largura: 124, tipo: "lista", opcoes: TIPOS },
    { campo: "insumo", titulo: "Insumo", largura: 260, tipo: "lista", opcoes: (l) => [{ valor: "", rotulo: "" }, ...(cadastro[l.tipo] ?? [])] },
    { titulo: "Descrição", largura: 240, valor: (l) => l._c.descricao, classe: (l) => (l._c.ok ? "" : "erro") },
    { titulo: "Un", largura: 40, valor: (l) => l._c.un },
    { campo: "coef", titulo: "Coeficiente por unidade (expressão)", largura: 120, tipo: "expr" },
    { titulo: "Qtd do serviço", largura: 70, tipo: "numero", valor: (l) => l._c.qtd_servico },
    { titulo: "Qtd total", largura: 76, tipo: "numero", valor: (l) => l._c.qtd_total },
    { titulo: "Preço unit.", largura: 86, tipo: "moeda", valor: (l) => l._c.preco },
    { titulo: "Total", largura: 96, tipo: "moeda", valor: (l) => l._c.total },
    { campo: "obs", titulo: "Observação", largura: 200 },
  ];
</script>

<div class="tela">
  <div class="linha cresce">
    <aside class="painel rolar">
      <h3>EAP</h3>
      <button class="no" class:ativo={filtro === ""} onclick={() => (filtro = "")}>Todos os serviços</button>
      {#each arvore as e (e.id)}
        <button class="no" class:sub={e._c.sub} class:ativo={filtro === e.codigo} onclick={() => (filtro = e.codigo)}>
          <span><b>{e.codigo}</b> {e.descricao}</span><em>{moeda(e._c.total)}</em>
        </button>
      {/each}
    </aside>
    <div class="col">
      <div class="servicos">
        <Grade tabela={T.servicos} linhas={servicos} colunas={colServ} novo={novoServico} bind:selecionado={servSel}
               titulo={filtro ? `Serviços de ${filtro}` : "Serviços"} />
      </div>
      <div class="comps">
        {#if servAtual}
          <div class="abas">{#each ABAS as [id, n]}<button class:ativa={aba === id} onclick={() => (aba = id)}>{n}</button>{/each}</div>
          <div class="sub-corpo">
          {#if aba === "requisitos"}
            <Grade tabela={T.requisitos} linhas={requisitos} colunas={colReq} novo={novoReq} bind:selecionado={reqSel}
                   titulo={`Requisitos de ${servAtual.codigo}`} vazio="Nenhuma ferramenta, qualificação ou EPI exigido." />
          {:else if aba === "prereq"}
            <Grade tabela={T.pre_requisitos} linhas={preReqs} colunas={colPre} novo={novoPre} bind:selecionado={preSel}
                   titulo={`Pré-requisitos de ${servAtual.codigo}`} vazio="Nenhum pré-requisito cadastrado para este serviço." />
          {:else if aba === "apontamentos"}
            <Grade tabela={T.apontamentos} linhas={aponts} colunas={colApt} novo={novoApt} bind:selecionado={aptSel}
                   titulo={`Realizado de ${servAtual.codigo}`} vazio="Nenhum apontamento neste serviço." />
          {:else}
          <Grade tabela={T.composicoes} linhas={composicoes} colunas={colComp} novo={novaComposicao} bind:selecionado={compSel}
                 titulo={`Insumos de ${servAtual.codigo} — ${servAtual.descricao}`}
                 vazio="Sem insumos. Use “Adicionar” ou lance valores diretos no serviço.">
            {#snippet ferramentas()}
              {#if calcServ}
                <span class="dica">Quantidade do serviço: {calcServ.qtd} {servAtual.un} · total {moeda(calcServ.total, 2)} ·
                  unitário {moeda(calcServ.unitario, 2)}/{servAtual.un}</span>
              {/if}
            {/snippet}
          </Grade>
          {/if}
          </div>
        {:else}
          <div class="painel vazio">Selecione um serviço para ver e editar os seus insumos (material, consumível,
            mão de obra, equipamento e terceiro).</div>
        {/if}
      </div>
    </div>
  </div>
</div>

<style>
  aside { width: 270px; padding: 8px; display: flex; flex-direction: column; gap: 2px; flex-shrink: 0; }
  aside h3 { margin: 2px 4px 6px; }
  .no { border: none; background: none; justify-content: space-between; text-align: left; padding: 5px 6px; border-radius: 4px;
    font-size: 12px; width: 100%; }
  .no span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .no em { font-style: normal; color: var(--texto-2); font-size: 11px; flex-shrink: 0; }
  .no.sub { padding-left: 20px; }
  .no:not(.sub) { font-weight: 600; }
  .no.ativo { background: var(--sel); }
  .col { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 10px; }
  .servicos { flex: 5; min-height: 0; }
  .comps { flex: 4; min-height: 0; display: flex; flex-direction: column; }
  .sub-corpo { flex: 1; min-height: 0; }
  .vazio { height: 100%; display: grid; place-items: center; color: var(--texto-2); padding: 20px; text-align: center; }
</style>
