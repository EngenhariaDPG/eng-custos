<!-- Cadastros de insumos: materiais, consumíveis, mão de obra, equipamentos e terceiros. -->
<script>
  import { app, T, CATEGORIAS, comCalculo, proximoCodigo } from "../lib/estado.svelte.js";
  import Grade from "../lib/Grade.svelte";

  const p = $derived(app.estado.projeto);
  const r = $derived(app.estado.resultado);
  let aba = $state("materiais");
  let sel = $state(null);

  const ABAS = [
    ["materiais", "Materiais"], ["consumiveis", "Consumíveis"], ["mao_obra", "Mão de obra"],
    ["equipamentos", "Equipamentos e maquinário"], ["terceiros", "Serviços de terceiros"],
  ];

  const usoQtd = { titulo: "Qtd no projeto", largura: 80, tipo: "numero", valor: (l) => l._c.qtd };
  const usoValor = { titulo: "Valor no projeto", largura: 100, tipo: "moeda0", valor: (l) => l._c.valor };

  const config = $derived({
    materiais: {
      linhas: comCalculo(p.materiais, r.materiais),
      novo: () => ({ id: 0, ordem: 0, codigo: proximoCodigo(p.materiais, "M"), descricao: "", un: "kg", categoria: "Aço",
        especificacao: "", peso_unit: 1, preco: 0, lead: 5, critico: false, obs: "" }),
      colunas: [
        { campo: "codigo", titulo: "Código", largura: 64 }, { campo: "descricao", titulo: "Descrição", largura: 280 },
        { campo: "un", titulo: "Un", largura: 44 },
        { campo: "categoria", titulo: "Categoria", largura: 100, tipo: "lista", opcoes: CATEGORIAS },
        { campo: "especificacao", titulo: "Especificação", largura: 170 },
        { campo: "peso_unit", titulo: "Peso unit. (kg)", largura: 70, tipo: "numero" },
        { campo: "preco", titulo: "Preço unit.", largura: 90, tipo: "moeda" },
        { campo: "lead", titulo: "Lead time (d.u.)", largura: 64, tipo: "inteiro" },
        { campo: "critico", titulo: "Crítico", largura: 50, tipo: "bool" },
        usoQtd, { titulo: "Peso total (kg)", largura: 76, tipo: "inteiro", valor: (l) => l._c.peso_total }, usoValor,
        { campo: "obs", titulo: "Fornecedor / observação", largura: 220 },
      ],
    },
    consumiveis: {
      linhas: comCalculo(p.consumiveis, r.consumiveis),
      novo: () => ({ id: 0, ordem: 0, codigo: proximoCodigo(p.consumiveis, "C"), descricao: "", un: "un", preco: 0, obs: "" }),
      colunas: [
        { campo: "codigo", titulo: "Código", largura: 64 }, { campo: "descricao", titulo: "Descrição", largura: 320 },
        { campo: "un", titulo: "Un", largura: 50 }, { campo: "preco", titulo: "Preço unit.", largura: 90, tipo: "moeda" },
        usoQtd, usoValor, { campo: "obs", titulo: "Observação", largura: 240 },
      ],
    },
    mao_obra: {
      linhas: comCalculo(p.mao_obra, r.mao_obra),
      novo: () => ({ id: 0, ordem: 0, codigo: "NOV", funcao: "Nova função", regime: "CLT", valor: 0, obs: "" }),
      colunas: [
        { campo: "codigo", titulo: "Código", largura: 60 }, { campo: "funcao", titulo: "Função", largura: 260 },
        { campo: "regime", titulo: "Regime", largura: 70, tipo: "lista", opcoes: ["CLT", "PJ"] },
        { campo: "valor", titulo: "Salário mensal (CLT) ou valor-hora (PJ)", largura: 120, tipo: "moeda" },
        { titulo: "Custo-hora", largura: 86, tipo: "moeda", valor: (l) => l._c.custo_unit },
        { titulo: "HH no projeto", largura: 80, tipo: "numero", casas: 1, valor: (l) => l._c.qtd }, usoValor,
        { campo: "obs", titulo: "Observação", largura: 240 },
      ],
      dica: "CLT: custo-hora = salário × (1 + encargos) ÷ horas pagas (Premissas). PJ: valor-hora digitado.",
    },
    equipamentos: {
      linhas: comCalculo(p.equipamentos, r.equipamentos),
      novo: () => ({ id: 0, ordem: 0, codigo: proximoCodigo(p.equipamentos, "EQ", 2), nome: "Novo equipamento",
        propriedade: "Própria", aquisicao: 0, vida_h: 10000, residual: 0.1, kw: 0, fator: 0.6, manut: 0.2, valor_hora: 0, obs: "" }),
      colunas: [
        { campo: "codigo", titulo: "Código", largura: 60 }, { campo: "nome", titulo: "Equipamento", largura: 240 },
        { campo: "propriedade", titulo: "Propriedade", largura: 86, tipo: "lista", opcoes: ["Própria", "Locada"] },
        { campo: "aquisicao", titulo: "Valor de aquisição", largura: 96, tipo: "moeda0" },
        { campo: "vida_h", titulo: "Vida útil (h)", largura: 70, tipo: "inteiro" },
        { campo: "residual", titulo: "Residual", largura: 60, tipo: "pct" },
        { campo: "kw", titulo: "Potência (kW)", largura: 64, tipo: "numero", casas: 1 },
        { campo: "fator", titulo: "Fator de carga", largura: 60, tipo: "pct" },
        { campo: "manut", titulo: "Manutenção (% da depreciação)", largura: 80, tipo: "pct" },
        { campo: "valor_hora", titulo: "R$/h digitado (locação ou fixo)", largura: 90, tipo: "moeda" },
        { titulo: "Custo-hora", largura: 84, tipo: "moeda", valor: (l) => l._c.custo_unit },
        { titulo: "Horas no projeto", largura: 76, tipo: "numero", casas: 1, valor: (l) => l._c.qtd }, usoValor,
        { campo: "obs", titulo: "Observação", largura: 200 },
      ],
      dica: "Própria: aquisição × (1 − residual) ÷ vida útil × (1 + manutenção) + kW × fator × R$/kWh. " +
        "R$/h digitado tem prioridade (use para locadas).",
    },
    terceiros: {
      linhas: comCalculo(p.terceiros, r.terceiros),
      novo: () => ({ id: 0, ordem: 0, codigo: proximoCodigo(p.terceiros, "T"), servico: "", un: "vb", preco: 0, lead: 0, obs: "" }),
      colunas: [
        { campo: "codigo", titulo: "Código", largura: 64 }, { campo: "servico", titulo: "Serviço", largura: 320 },
        { campo: "un", titulo: "Un", largura: 50 }, { campo: "preco", titulo: "Preço unit.", largura: 90, tipo: "moeda" },
        { campo: "lead", titulo: "Lead time (d.u.)", largura: 64, tipo: "inteiro" }, usoQtd, usoValor,
        { campo: "obs", titulo: "Fornecedor / observação", largura: 240 },
      ],
    },
  });
  const atual = $derived(config[aba]);
</script>

<div class="tela">
  <div class="abas">
    {#each ABAS as [id, nome]}<button class:ativa={aba === id} onclick={() => { aba = id; sel = null; }}>{nome}</button>{/each}
  </div>
  {#if atual.dica}<p class="dica">{atual.dica}</p>{/if}
  <div class="cresce">
    {#key aba}
      <Grade tabela={T[aba]} linhas={atual.linhas} colunas={atual.colunas} novo={atual.novo} bind:selecionado={sel} />
    {/key}
  </div>
  <p class="dica">Trocar um código aqui atualiza automaticamente as composições que usam o insumo.</p>
</div>

<style>
  p { margin: 0; }
</style>
