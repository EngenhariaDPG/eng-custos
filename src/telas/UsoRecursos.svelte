<!--
  Uso de recursos ("Resource Usage" do MS Project): HH necessárias de cada função por semana,
  comparadas com a capacidade das pessoas cadastradas nessa função (pessoas × dias úteis × horas/dia).
  Célula vermelha = superalocação (falta gente ou é preciso nivelar). Sem pessoas cadastradas a
  capacidade fica em branco.
-->
<script>
  import { app, nivelarRecursos, limparNivelamento } from "../lib/estado.svelte.js";
  import { num, pct, dataCurta, data } from "../lib/formato.js";

  const p = $derived(app.estado.projeto);
  const r = $derived(app.estado.resultado);
  let selecionada = $state(null);

  const nomeFuncao = (cod) => p.mao_obra.find((m) => m.codigo === cod)?.funcao ?? cod;
  const usos = $derived(r.uso_recursos.filter((u) => u.demanda.some((d) => d > 0)));
  const atual = $derived(usos.find((u) => u.codigo === selecionada) ?? usos[0]);
  const totalSemana = $derived(r.semanas.map((_, w) => usos.reduce((a, u) => a + u.demanda[w], 0)));

  // cor da célula conforme a ocupação
  function cor(d, c) {
    if (d <= 0) return "";
    if (!c) return "#eef2f7";
    const o = d / c;
    if (o > 1.0001) return "#f8c9c9";
    if (o > 0.85) return "#ffe7b3";
    return `rgba(31,170,120,${0.12 + 0.35 * o})`;
  }

  // gráfico de barras: demanda x capacidade da função selecionada
  const H = 180;
  const maxY = $derived(Math.max(1, ...(atual?.demanda ?? [0]), ...(atual?.capacidade ?? [0])));
  const bw = $derived(Math.max(10, Math.min(28, 900 / Math.max(1, r.semanas.length))));
</script>

<div class="tela">
  <div class="painel barra-ferramentas">
    <strong>Uso de recursos</strong>
    <span class="dica">HH por semana × capacidade. Cadastre as pessoas e a função de cada uma em “Pessoas, qualificações e EPIs”.</span>
    <button class="pequeno" onclick={nivelarRecursos} title="Atrasa tarefas até caber na capacidade">⚖ Nivelar recursos</button>
    <button class="pequeno" disabled={!p.eap.some((e) => e.atraso_nivel > 0)} onclick={limparNivelamento}>Limpar nivelamento</button>
    <span class="espaco"></span>
    <span class="legenda"><i style="background:rgba(31,170,120,.35)"></i>até 85% <i style="background:#ffe7b3"></i>85–100%
      <i style="background:#f8c9c9"></i>superalocado <i style="background:#eef2f7"></i>sem pessoas cadastradas</span>
  </div>

  <div class="painel cresce rolar">
    <table>
      <thead>
        <tr>
          <th class="fixa">Função</th><th>Pessoas</th><th>HH total</th><th>Pico</th><th>Sem. acima</th>
          {#each r.semanas as s}<th class="sem">{dataCurta(s.inicio)}</th>{/each}
        </tr>
      </thead>
      <tbody>
        {#each usos as u (u.codigo)}
          <tr class:sel={atual?.codigo === u.codigo} onclick={() => (selecionada = u.codigo)}>
            <td class="fixa"><strong>{u.codigo}</strong> {nomeFuncao(u.codigo)}</td>
            <td class="n">{u.pessoas || "—"}</td>
            <td class="n">{num(u.demanda.reduce((a, b) => a + b, 0), 0)}</td>
            <td class="n" class:ruim={u.pico_ocupacao > 1}>{u.pessoas ? pct(u.pico_ocupacao, 0) : "—"}</td>
            <td class="n" class:ruim={u.semanas_superalocadas > 0}>{u.pessoas ? u.semanas_superalocadas : "—"}</td>
            {#each u.demanda as d, w}
              <td class="n cel" style:background={cor(d, u.capacidade[w])}
                  title="{nomeFuncao(u.codigo)} · semana de {data(r.semanas[w].inicio)}: {num(d, 1)} HH{u.capacidade[w] ? ` de ${num(u.capacidade[w], 0)} disponíveis` : ''}">
                {d > 0 ? num(d, 0) : ""}
              </td>
            {/each}
          </tr>
        {/each}
        <tr class="total">
          <td class="fixa">Total</td><td></td><td class="n">{num(totalSemana.reduce((a, b) => a + b, 0), 0)}</td><td></td><td></td>
          {#each totalSemana as t}<td class="n">{t > 0 ? num(t, 0) : ""}</td>{/each}
        </tr>
      </tbody>
    </table>
  </div>

  {#if atual}
    <div class="painel grafico">
      <h3>{atual.codigo} – {nomeFuncao(atual.codigo)}: HH necessárias × capacidade</h3>
      <div class="rolar">
        <svg width={r.semanas.length * (bw + 4) + 60} height={H + 30}>
          {#each [0, 0.5, 1] as f}
            <line x1="40" x2={r.semanas.length * (bw + 4) + 50} y1={H - f * (H - 10)} y2={H - f * (H - 10)} stroke="#edf0f4" />
            <text x="34" y={H - f * (H - 10) + 3} text-anchor="end" class="eixo">{num(maxY * f, 0)}</text>
          {/each}
          {#each atual.demanda as d, w}
            {@const c = atual.capacidade[w]}
            {@const xw = 44 + w * (bw + 4)}
            <rect x={xw} y={H - (d / maxY) * (H - 10)} width={bw} height={(d / maxY) * (H - 10)} rx="2"
                  fill={c && d > c + 1e-6 ? "#d64545" : "#3b82d6"}>
              <title>{data(r.semanas[w].inicio)}: {num(d, 1)} HH{c ? ` / ${num(c, 0)} disponíveis` : ""}</title>
            </rect>
            {#if c}
              <line x1={xw - 2} x2={xw + bw + 2} y1={H - (c / maxY) * (H - 10)} y2={H - (c / maxY) * (H - 10)} stroke="#1d2430" stroke-width="2" />
            {/if}
            {#if w % Math.max(1, Math.ceil(40 / (bw + 4))) === 0}
              <text x={xw} y={H + 14} class="eixo">{dataCurta(r.semanas[w].inicio)}</text>
            {/if}
          {/each}
        </svg>
      </div>
      <p class="dica">Barra = HH necessárias; traço preto = capacidade da semana. Para resolver uma superalocação: arraste tarefas
        com folga no Gantt, aumente a duração da sub-etapa ou cadastre mais pessoas nessa função.</p>
    </div>
  {/if}
</div>

<style>
  .legenda { font-size: 11px; display: inline-flex; gap: 5px; align-items: center; }
  .legenda i { width: 12px; height: 12px; border-radius: 3px; display: inline-block; border: 1px solid #d3d8e0; }
  table { border-collapse: collapse; font-size: 12px; }
  th, td { border-bottom: 1px solid #eef1f4; padding: 4px 6px; white-space: nowrap; }
  th { background: #fafbfc; position: sticky; top: 0; z-index: 1; font-weight: 600; color: var(--texto-2); font-size: 11px; }
  .fixa { position: sticky; left: 0; background: #fff; z-index: 2; min-width: 230px; text-align: left; }
  th.fixa { z-index: 3; background: #fafbfc; }
  .sem { min-width: 42px; }
  .n { text-align: right; }
  .cel { font-size: 11px; }
  tr { cursor: default; }
  tr.sel .fixa { background: var(--sel); }
  tr.total td { font-weight: 700; border-top: 2px solid var(--borda); }
  .grafico { padding: 10px 12px; flex-shrink: 0; }
  .eixo { font-size: 10px; fill: #8a93a2; }
</style>
