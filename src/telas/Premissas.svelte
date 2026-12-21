<!-- Premissas gerais, parâmetros do projeto (variáveis das expressões) e feriados. -->
<script>
  import { app, T, salvarConfig, comCalculo } from "../lib/estado.svelte.js";
  import { num, pct, lerNumero } from "../lib/formato.js";
  import Grade from "../lib/Grade.svelte";

  const cfg = $derived(app.estado.projeto.config);
  const p = $derived(app.estado.projeto);
  let selP = $state(null);

  // campos da configuração: [campo, rótulo, tipo, observação]
  const CAMPOS = [
    ["nome", "Nome do projeto", "texto", ""],
    ["data_inicio", "Data de início", "data", "Primeiro dia útil do projeto"],
    ["horas_dia", "Horas produtivas por dia por pessoa", "numero", "44 h ÷ 5 = 8,8"],
    ["encargos", "Encargos + benefícios sobre o salário CLT", "pct", "Validar com o contador"],
    ["horas_mes", "Horas pagas por mês (divisor)", "numero", ""],
    ["p_kwh", "Energia elétrica (R$/kWh)", "numero", "Custo-hora das máquinas próprias"],
    ["cif_pct", "Custos indiretos de fabricação sobre a MO direta", "pct", "Galpão, administração, energia geral"],
    ["conting", "Contingência sobre o custo direto", "pct", "Com cotação firme 3–5%; sem, 8–12%"],
    ["impostos", "Impostos sobre a venda (alíquota efetiva)", "pct", ""],
    ["margem", "Margem líquida desejada", "pct", ""],
    ["n_lote", "Unidades no lote", "numero", "Dilui os serviços não recorrentes"],
  ];

  function mostrar(campo, tipo) {
    const v = cfg[campo];
    return tipo === "pct" ? pct(v, 1) : tipo === "numero" ? num(v, 2) : v;
  }

  async function gravar(campo, tipo, texto) {
    let v = texto;
    if (tipo === "numero") v = lerNumero(texto);
    if (tipo === "pct") v = lerNumero(texto) / 100;
    if (v === undefined || Number.isNaN(v)) return;
    await salvarConfig({ ...cfg, [campo]: v });
  }

  // valor calculado de cada parâmetro (avaliado na ordem)
  const colParam = [
    { campo: "nome", titulo: "Nome (use nas expressões)", largura: 160 },
    { campo: "descricao", titulo: "Descrição", largura: 300 },
    { campo: "valor", titulo: "Valor (número ou expressão)", largura: 180, tipo: "expr" },
  ];
</script>

<div class="tela">
  <div class="linha cresce">
    <div class="painel form rolar">
      <h2>Premissas gerais</h2>
      {#each CAMPOS as [campo, rotulo, tipo, obs]}
        <label>
          <span>{rotulo}</span>
          {#key cfg[campo]}
            <input type={tipo === "data" ? "date" : "text"} value={mostrar(campo, tipo)}
                   onchange={(e) => gravar(campo, tipo, e.currentTarget.value)} />
          {/key}
          <small>{obs}</small>
        </label>
      {/each}
    </div>
    <div class="col">
      <div class="cresce">
        <Grade tabela={T.parametros} linhas={comCalculo(p.parametros, [])} colunas={colParam} bind:selecionado={selP}
               titulo="Parâmetros do projeto"
               novo={() => ({ id: 0, ordem: 0, nome: "Novo_parametro", descricao: "", valor: "0" })}>
          {#snippet ferramentas()}<span class="dica">Ex.: N_Torre = 20; use “=N_Torre*2” em quantidades e coeficientes. Renomear atualiza as expressões.</span>{/snippet}
        </Grade>
      </div>
      <div class="painel nota">
        Dias trabalhados da semana, feriados, recessos e sábados extras ficam na tela
        <button class="pequeno" onclick={() => (app.tela = "calendario")}>Calendário →</button>
      </div>
    </div>
  </div>
</div>

<style>
  .form { width: 460px; padding: 14px 16px; display: flex; flex-direction: column; gap: 10px; flex-shrink: 0; }
  label { display: grid; grid-template-columns: 1fr 140px; gap: 2px 10px; align-items: center; }
  label span { font-size: 12px; }
  label input { padding: 5px 7px; border: 1px solid var(--borda-forte); border-radius: 4px; color: var(--entrada); text-align: right; }
  label small { grid-column: 1 / -1; color: var(--texto-2); font-size: 11px; }
  .nota { padding: 10px 12px; display: flex; gap: 8px; align-items: center; color: var(--texto-2); }
  .col { flex: 1; display: flex; flex-direction: column; gap: 10px; min-width: 0; }
</style>
