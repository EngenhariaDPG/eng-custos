<!--
  EAP e cronograma: etapas (E01) e sub-etapas (E01.01) com predecessoras, durações, datas e custos,
  e o Gantt logo abaixo.
-->
<script>
  import { app, T, comCalculo, salvarRegistro, RESTRICOES } from "../lib/estado.svelte.js";
  import Grade from "../lib/Grade.svelte";
  import Gantt from "../lib/graficos/Gantt.svelte";

  const p = $derived(app.estado.projeto);
  const r = $derived(app.estado.resultado);
  const linhas = $derived(comCalculo(p.eap, r.eap));
  let selecionado = $state(null);

  const codigos = $derived(p.eap.map((e) => e.codigo).filter(Boolean));
  const etapaDe = (c) => String(c ?? "").split(".")[0];
  const num2 = (n) => String(n).padStart(2, "0");

  async function novaEtapa() {
    const nums = codigos.filter((c) => !c.includes(".")).map((c) => Number(c.replace(/\D/g, "")) || 0);
    const codigo = "E" + num2(Math.max(0, ...nums) + 1);
    const ultimo = p.eap.at(-1);
    await salvarRegistro(T.eap, { ...vazio(), codigo, descricao: "Nova etapa" }, ultimo?.id ?? null);
  }

  async function novaSub() {
    const etapa = etapaDe(selecionado?.codigo ?? p.eap.filter((e) => !e.codigo.includes(".")).at(-1)?.codigo);
    if (!etapa) return novaEtapa();
    const subs = p.eap.filter((e) => e.codigo.startsWith(etapa + "."));
    const n = Math.max(0, ...subs.map((e) => Number(e.codigo.split(".")[1]) || 0)) + 1;
    const anterior = subs.at(-1) ?? p.eap.find((e) => e.codigo === etapa);
    await salvarRegistro(T.eap, {
      ...vazio(), codigo: `${etapa}.${num2(n)}`, descricao: "Nova sub-etapa", duracao: 5,
      predecessoras: subs.at(-1)?.codigo ?? "",
    }, anterior?.id ?? null);
  }

  const vazio = () => ({ id: 0, ordem: 0, codigo: "", descricao: "", predecessoras: "", duracao: 0,
    restricao: "", restricao_data: null, data_limite: null, manual: false, inicio_manual: null, atraso_nivel: 0 });

  const colunas = [
    { campo: "codigo", titulo: "Código", largura: 70 },
    { campo: "descricao", titulo: "Descrição", largura: 300 },
    { campo: "predecessoras", titulo: "Predecessoras", largura: 150,
      dica: "Como no MS Project: E03.01; E04.01II+2; E05TT-1 (TI término-início, II início-início, TT, IT; ± atraso em d.u.)" },
    { campo: "duracao", titulo: "Duração (d.u.)", largura: 64, tipo: "inteiro",
      dica: "Sub-etapas e etapas sem sub-etapas. 0 = marco" },
    { campo: "restricao", titulo: "Restrição", largura: 150, tipo: "lista", opcoes: ["", ...RESTRICOES] },
    { campo: "restricao_data", titulo: "Data da restrição", largura: 92, tipo: "data" },
    { campo: "manual", titulo: "Manual", largura: 52, tipo: "bool",
      dica: "Agendamento manual: começa no “Início manual”, sem olhar predecessoras e restrições" },
    { campo: "inicio_manual", titulo: "Início manual", largura: 92, tipo: "data" },
    { campo: "atraso_nivel", titulo: "Atraso nivel. (d.u.)", largura: 62, tipo: "inteiro",
      dica: "Preenchido por “Nivelar recursos” no Gantt; zere para desfazer" },
    { campo: "data_limite", titulo: "Data-limite", largura: 92, tipo: "data", dica: "Prazo; avisa se o término passar" },
    { titulo: "Início", largura: 82, tipo: "data", valor: (l) => l._c.ini },
    { titulo: "Fim", largura: 82, tipo: "data", valor: (l) => l._c.fim },
    { titulo: "Dias úteis", largura: 52, tipo: "inteiro", valor: (l) => l._c.dias_uteis },
    { titulo: "Folga total", largura: 52, tipo: "inteiro", valor: (l) => l._c.folga_total,
      classe: (l) => (l._c.critico ? "ruim" : "") },
    { titulo: "Folga livre", largura: 52, tipo: "inteiro", valor: (l) => l._c.folga_livre },
    { titulo: "Crítica", largura: 50, valor: (l) => (l._c.critico ? "Sim" : ""), classe: (l) => (l._c.critico ? "ruim" : "") },
    { titulo: "% concl.", largura: 56, tipo: "pct", valor: (l) => l._c.concluido },
    { titulo: "Material", largura: 92, tipo: "moeda0", valor: (l) => l._c.custos?.mat },
    { titulo: "Consumíveis", largura: 84, tipo: "moeda0", valor: (l) => l._c.custos?.con },
    { titulo: "Mão de obra", largura: 92, tipo: "moeda0", valor: (l) => l._c.custos?.mo },
    { titulo: "Equipamentos", largura: 88, tipo: "moeda0", valor: (l) => l._c.custos?.eq },
    { titulo: "Terceiros", largura: 84, tipo: "moeda0", valor: (l) => l._c.custos?.ter },
    { titulo: "Total", largura: 98, tipo: "moeda0", valor: (l) => l._c.total },
    { titulo: "% do direto", largura: 58, tipo: "pct", valor: (l) => l._c.pct },
    { titulo: "HH", largura: 56, tipo: "inteiro", valor: (l) => l._c.hh },
    { titulo: "Horas-máq.", largura: 60, tipo: "inteiro", valor: (l) => l._c.hm },
    { titulo: "Pessoas (pico)", largura: 56, tipo: "inteiro", valor: (l) => l._c.pessoas },
    { titulo: "Avisos", largura: 260, valor: (l) => l._c.avisos?.join("; "), classe: () => "erro" },
  ];

  const gantt = $derived(linhas.filter((l) => l.codigo).map((l) => ({
    rotulo: `${l.codigo} ${l.descricao}`, ini: l._c.ini, fim: l._c.fim, etapa: !l._c.sub,
    critico: l._c.critico, marco: l._c.marco, concluido: l._c.concluido,
  })));
</script>

<div class="tela">
  <div class="cresce">
    <Grade tabela={T.eap} {linhas} {colunas} bind:selecionado titulo="EAP e cronograma"
           classeLinha={(l) => (l._c.sub ? "" : "etapa")} vazio="Sem etapas. Use “+ Etapa”.">
      {#snippet ferramentas()}
        <button class="primario pequeno" onclick={novaEtapa}>+ Etapa</button>
        <button class="primario pequeno" onclick={novaSub} title="Cria uma sub-etapa na etapa da linha selecionada">+ Sub-etapa</button>
        <span class="dica">Código com ponto = sub-etapa. Etapa com sub-etapas resume as datas e custos delas. Vermelho = caminho crítico.</span>
        <span class="espaco"></span>
        <button class="pequeno" onclick={() => (app.tela = "gantt")}>Abrir Gantt interativo →</button>
      {/snippet}
    </Grade>
  </div>
  <div class="painel gantt rolar">
    <h3>Gantt</h3>
    <Gantt linhas={gantt} />
  </div>
</div>

<style>
  .cresce { flex: 3; }
  .gantt { flex: 2; min-height: 160px; padding: 8px 12px; }
</style>
