<!--
  Calendário do projeto (como o "Alterar período de trabalho" do MS Project):
  - dias da semana trabalhados (ex.: segunda a sexta, ou incluir sábado);
  - exceções: feriados e recessos (não trabalha) e dias extras trabalhados (ex.: um sábado);
  - visão mensal com os dias úteis, exceções e o período do projeto. Clique num dia para alternar.
-->
<script>
  import { app, T, salvarConfig, salvarRegistro, excluirRegistros, comCalculo, DIAS_SEMANA } from "../lib/estado.svelte.js";
  import { data } from "../lib/formato.js";
  import { calendario, iso, ms, DIA } from "../lib/cronograma.js";
  import Grade from "../lib/Grade.svelte";

  const p = $derived(app.estado.projeto);
  const r = $derived(app.estado.resultado);
  const cfg = $derived(p.config);
  const cal = $derived(calendario(p));
  const mascara = $derived(String(cfg.dias_semana || "1111100"));
  let sel = $state(null);

  async function alternarDiaSemana(k) {
    const m = mascara.split("");
    m[k] = m[k] === "1" ? "0" : "1";
    if (!m.includes("1")) return; // pelo menos um dia trabalhado
    await salvarConfig({ ...cfg, dias_semana: m.join("") });
  }

  // ---- meses exibidos: do início do projeto até o término (mínimo 3) ----
  let deslocamento = $state(0);
  const meses = $derived.by(() => {
    const ini = new Date(cfg.data_inicio + "T00:00:00");
    const fim = r.resumo.data_fim ? new Date(r.resumo.data_fim + "T00:00:00") : ini;
    const n = Math.max(3, (fim.getFullYear() - ini.getFullYear()) * 12 + fim.getMonth() - ini.getMonth() + 1);
    return Array.from({ length: Math.min(n, 12) }, (_, k) => new Date(ini.getFullYear(), ini.getMonth() + k + deslocamento, 1));
  });
  const NOMES = ["Janeiro", "Fevereiro", "Março", "Abril", "Maio", "Junho", "Julho", "Agosto", "Setembro", "Outubro", "Novembro", "Dezembro"];

  function diasDoMes(m) {
    const primeiro = new Date(m);
    const vazio = (primeiro.getDay() + 6) % 7;
    const n = new Date(m.getFullYear(), m.getMonth() + 1, 0).getDate();
    return [...Array(vazio).fill(null), ...Array.from({ length: n }, (_, k) => iso(new Date(m.getFullYear(), m.getMonth(), k + 1).getTime()))];
  }
  const noProjeto = (d) => d >= cfg.data_inicio && (!r.resumo.data_fim || d <= r.resumo.data_fim);

  /** Clique num dia: cria/remove a exceção (feriado se for dia útil; dia extra trabalhado se não for). */
  async function alternarDia(d) {
    const existente = p.feriados.find((f) => f.data === d);
    if (existente) return excluirRegistros(T.feriados, [existente.id], `(${data(d)} – ${existente.descricao})`);
    const util = cal.util(d);
    await salvarRegistro(T.feriados, { id: 0, data: d, descricao: util ? "Folga" : "Dia extra trabalhado", trabalha: !util });
  }

  const colunas = [
    { campo: "data", titulo: "Data", largura: 100, tipo: "data" },
    { campo: "descricao", titulo: "Descrição", largura: 240 },
    { campo: "trabalha", titulo: "Trabalha?", largura: 70, tipo: "bool",
      dica: "Marcado = dia extra trabalhado (ex.: sábado). Desmarcado = feriado/recesso" },
    { titulo: "Dia", largura: 50, valor: (l) => (l.data ? DIAS_SEMANA[(new Date(l.data + "T00:00:00").getDay() + 6) % 7] : "") },
  ];
  const lista = $derived(comCalculo([...p.feriados].sort((a, b) => (a.data < b.data ? -1 : 1)), []));
  const nUteis = $derived.by(() => {
    if (!r.resumo.data_fim) return 0;
    let n = 0;
    for (let t = ms(cfg.data_inicio); t <= ms(r.resumo.data_fim); t += DIA) if (cal.util(iso(t + 3600000))) n++;
    return n;
  });
</script>

<div class="tela">
  <div class="linha cresce">
    <div class="col esq">
      <div class="painel bloco">
        <h3>Semana de trabalho</h3>
        <div class="semana">
          {#each DIAS_SEMANA as d, k}
            <button class:on={mascara[k] === "1"} onclick={() => alternarDiaSemana(k)}>{d}</button>
          {/each}
        </div>
        <p class="dica">{cfg.horas_dia} h produtivas por dia (em Premissas). Projeto: {data(cfg.data_inicio)} a
          {data(r.resumo.data_fim)} · {nUteis} dias úteis.</p>
      </div>
      <div class="cresce">
        <Grade tabela={T.feriados} linhas={lista} {colunas} bind:selecionado={sel} podeMover={false}
               titulo="Exceções (feriados, recessos e dias extras)"
               novo={() => ({ id: 0, data: cfg.data_inicio, descricao: "Feriado", trabalha: false })} />
      </div>
    </div>
    <div class="painel cresce rolar meses-painel">
      <div class="barra">
        <button class="pequeno" onclick={() => (deslocamento -= 3)}>◀</button>
        <button class="pequeno" onclick={() => (deslocamento = 0)}>Início do projeto</button>
        <button class="pequeno" onclick={() => (deslocamento += 3)}>▶</button>
        <span class="legenda"><i class="util"></i>útil <i class="folga"></i>não útil <i class="feriado"></i>feriado/folga
          <i class="extra"></i>extra trabalhado <i class="proj"></i>período do projeto</span>
        <span class="dica">Clique num dia para criar ou remover uma exceção.</span>
      </div>
      <div class="meses">
        {#each meses as m}
          <div class="mes">
            <div class="titulo">{NOMES[m.getMonth()]} {m.getFullYear()}</div>
            <div class="grade7">
              {#each DIAS_SEMANA as d}<span class="cab">{d[0]}</span>{/each}
              {#each diasDoMes(m) as d}
                {#if d}
                  <button class="dia" class:util={cal.util(d)} class:feriado={cal.feriado(d)} class:extra={cal.extra(d)}
                          class:proj={noProjeto(d)} title={p.feriados.find((f) => f.data === d)?.descricao ?? ""}
                          onclick={() => alternarDia(d)}>{Number(d.slice(8))}</button>
                {:else}<span></span>{/if}
              {/each}
            </div>
          </div>
        {/each}
      </div>
    </div>
  </div>
</div>

<style>
  .esq { width: 520px; flex-shrink: 0; display: flex; flex-direction: column; gap: 10px; }
  .bloco { padding: 12px 14px; display: flex; flex-direction: column; gap: 8px; }
  .semana { display: flex; gap: 4px; }
  .semana button { flex: 1; justify-content: center; }
  .semana button.on { background: var(--destaque); border-color: var(--destaque); color: #fff; }
  .meses-painel { padding: 10px 14px; }
  .barra { display: flex; gap: 6px; align-items: center; flex-wrap: wrap; margin-bottom: 10px; }
  .legenda { font-size: 11px; display: inline-flex; gap: 5px; align-items: center; margin-left: 8px; }
  .legenda i { width: 12px; height: 12px; border-radius: 3px; display: inline-block; border: 1px solid #d3d8e0; }
  .legenda i.util { background: #fff; } .legenda i.folga { background: #eceff3; }
  .legenda i.feriado { background: #fbd5d5; } .legenda i.extra { background: #c9efdc; }
  .legenda i.proj { border: 2px solid var(--destaque); }
  .meses { display: grid; grid-template-columns: repeat(auto-fill, minmax(230px, 1fr)); gap: 16px; }
  .titulo { font-weight: 600; margin-bottom: 4px; }
  .grade7 { display: grid; grid-template-columns: repeat(7, 1fr); gap: 2px; }
  .cab { font-size: 10px; color: var(--texto-2); text-align: center; }
  .dia { padding: 4px 0; justify-content: center; font-size: 11px; background: #eceff3; border: 1px solid transparent; color: #8a93a2; }
  .dia.util { background: #fff; color: var(--texto); border-color: #e3e7ed; }
  .dia.feriado { background: #fbd5d5; color: #8d1f1f; }
  .dia.extra { background: #c9efdc; color: #0d5c3f; }
  .dia.proj { box-shadow: inset 0 -2px 0 var(--destaque); }
</style>
