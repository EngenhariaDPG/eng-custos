<!-- Equipe e máquinas por etapa: HH por função, pessoas necessárias e horas por equipamento. -->
<script>
  import { app } from "../lib/estado.svelte.js";
  import { num } from "../lib/formato.js";

  const p = $derived(app.estado.projeto);
  const r = $derived(app.estado.resultado);
  let modo = $state("pessoas");
  const MODOS = [["pessoas", "Pessoas necessárias"], ["hh", "Horas-homem"], ["maquinas", "Horas-máquina"]];

  const colunas = $derived(modo === "maquinas" ? r.equipe.equipamentos : r.equipe.funcoes);
  const nomes = $derived(modo === "maquinas"
    ? Object.fromEntries(p.equipamentos.map((e) => [e.codigo, e.nome]))
    : Object.fromEntries(p.mao_obra.map((m) => [m.codigo, m.funcao])));
  const linhas = $derived(p.eap.map((e, i) => ({ e, c: r.eap[i], q: r.equipe.linhas[i] })).filter((x) => x.e.codigo));
  const valores = (q) => (modo === "pessoas" ? q.pessoas : modo === "hh" ? q.hh : q.horas_eq);
  const total = (q) => valores(q).reduce((a, b) => a + b, 0);
  // maior valor da tabela, para a intensidade da cor de fundo
  const maximo = $derived(Math.max(1, ...linhas.flatMap((x) => (x.c.sub ? valores(x.q) : []))));
</script>

<div class="tela">
  <div class="abas">{#each MODOS as [id, n]}<button class:ativa={modo === id} onclick={() => (modo = id)}>{n}</button>{/each}</div>
  <p class="dica">
    {#if modo === "pessoas"}Pessoas = arredondar para cima (HH da função ÷ (dias úteis × {p.config.horas_dia} h/dia)).
      Pico do projeto: <b>{r.resumo.pico_pessoas}</b> pessoas.
    {:else if modo === "hh"}Horas-homem de cada função em cada etapa e sub-etapa (vêm das composições).
    {:else}Horas de uso de cada equipamento (vêm das composições).{/if}
  </p>
  <div class="painel cresce rolar">
    <table>
      <thead>
        <tr>
          <th class="cod">Código</th><th class="desc">Etapa / sub-etapa</th><th>Dias úteis</th>
          {#each colunas as c}<th title={nomes[c]}>{c}</th>{/each}
          <th>Total</th>
        </tr>
      </thead>
      <tbody>
        {#each linhas as { e, c, q } (e.id)}
          <tr class:etapa={!c.sub}>
            <td class="cod">{e.codigo}</td><td class="desc">{e.descricao}</td><td>{c.dias_uteis || ""}</td>
            {#each valores(q) as v}
              <td style:background={c.sub && v > 0 ? `rgba(37,125,224,${0.08 + 0.5 * (v / maximo)})` : null}>
                {v > 0 ? num(v, modo === "pessoas" ? 0 : 1) : ""}</td>
            {/each}
            <td class="tot">{num(total(q), modo === "pessoas" ? 0 : 1, true)}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
</div>

<style>
  p { margin: 0; }
  table { border-collapse: separate; border-spacing: 0; font-size: 12px; }
  th { position: sticky; top: 0; background: #e9edf2; padding: 5px 8px; border-bottom: 1px solid var(--borda-forte); z-index: 1; }
  td { padding: 3px 8px; border-bottom: 1px solid #edf0f3; text-align: right; min-width: 46px; }
  .cod, .desc { text-align: left; }
  .desc { min-width: 280px; }
  tr.etapa td { background: var(--etapa-fundo); font-weight: 600; }
  .tot { font-weight: 600; }
</style>
