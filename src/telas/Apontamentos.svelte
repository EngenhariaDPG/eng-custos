<!--
  Apontamentos de realizado: horas trabalhadas, horas de máquina, materiais e despesas por serviço.
  Valor vazio (zero) = calculado: quantidade × custo-hora da pessoa/equipamento ou preço do insumo.
-->
<script>
  import { app, T, TIPOS, comCalculo, opcoes, hojeIso } from "../lib/estado.svelte.js";
  import { moeda, num } from "../lib/formato.js";
  import Grade from "../lib/Grade.svelte";

  const p = $derived(app.estado.projeto);
  const ex = $derived(app.estado.resultado.execucao);
  let sel = $state(null);
  let fServ = $state("");

  const recursos = (tipo) => ({
    "Mão de obra": opcoes(p.pessoas, "nome"),
    "Equipamento": opcoes(p.equipamentos, "nome"),
    "Material": opcoes(p.materiais, "descricao"),
    "Consumível": opcoes(p.consumiveis, "descricao"),
    "Terceiro": opcoes(p.terceiros, "servico"),
  })[tipo] ?? [];
  const linhas = $derived(comCalculo(p.apontamentos, ex.apontamentos).filter((a) => !fServ || a.servico === fServ));
  const colunas = [
    { campo: "data", titulo: "Data", largura: 90, tipo: "data" },
    { campo: "servico", titulo: "Serviço", largura: 230, tipo: "lista", opcoes: () => opcoes(p.servicos, "descricao") },
    { campo: "tipo", titulo: "Tipo", largura: 110, tipo: "lista", opcoes: TIPOS },
    { campo: "recurso", titulo: "Pessoa / equipamento / insumo", largura: 230, tipo: "lista", opcoes: (l) => recursos(l.tipo) },
    { campo: "descricao", titulo: "Descrição", largura: 220 },
    { campo: "quantidade", titulo: "Horas ou quantidade", largura: 80, tipo: "numero" },
    { campo: "valor", titulo: "Valor digitado (vazio = automático)", largura: 100, tipo: "moeda" },
    { titulo: "Valor considerado", largura: 100, tipo: "moeda", valor: (l) => l._c.valor,
      classe: (l) => (l._c.ok ? "" : "erro") },
    { campo: "obs", titulo: "Observação", largura: 200 },
  ];
  const novo = () => ({ id: 0, ordem: 0, data: hojeIso(), servico: fServ || sel?.servico || "", tipo: sel?.tipo ?? "Mão de obra",
    recurso: "", descricao: "", quantidade: 0, valor: 0, obs: "" });
  const total = $derived(linhas.reduce((a, l) => a + (l._c.valor ?? 0), 0));
  const horas = $derived(linhas.filter((l) => l.tipo === "Mão de obra").reduce((a, l) => a + l.quantidade, 0));
</script>

<div class="tela">
  <div class="cresce">
    <Grade tabela={T.apontamentos} {linhas} {colunas} {novo} bind:selecionado={sel} titulo="Apontamentos de realizado"
           vazio="Nenhum apontamento. Lance horas, materiais e despesas à medida que o serviço é executado.">
      {#snippet ferramentas()}
        <select bind:value={fServ}><option value="">Todos os serviços</option>
          {#each p.servicos as s}<option value={s.codigo}>{s.codigo} {s.descricao}</option>{/each}</select>
        <span class="dica">Total {moeda(total, 2)} · {num(horas, 1)} h de mão de obra</span>
      {/snippet}
    </Grade>
  </div>
  <p class="dica">Mão de obra: escolha a pessoa — o custo-hora vem da função dela. Equipamento: horas × custo-hora.
    Material, consumível e terceiro: quantidade × preço do cadastro. Para despesas sem cadastro, digite o valor.</p>
</div>

<style>
  select { border: 1px solid var(--borda-forte); border-radius: 4px; padding: 3px 5px; }
  p { margin: 0; }
</style>
