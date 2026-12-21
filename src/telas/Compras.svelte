<!-- Compras e contratações: o que pedir, quanto, quando é necessário e até quando pedir. -->
<script>
  import { app, T, salvarRegistro, hojeIso } from "../lib/estado.svelte.js";
  import { num, moeda, data } from "../lib/formato.js";

  const p = $derived(app.estado.projeto);
  const r = $derived(app.estado.resultado);
  let soCriticos = $state(false);

  const ordenar = (a, b) => (a.c.pedir_ate ?? "9999").localeCompare(b.c.pedir_ate ?? "9999");
  const materiais = $derived(p.materiais.map((m, i) => ({ m, c: r.materiais[i] }))
    .filter((x) => x.c.qtd > 0 && (!soCriticos || x.m.critico)).sort(ordenar));
  const terceiros = $derived(p.terceiros.map((m, i) => ({ m, c: r.terceiros[i] })).filter((x) => x.c.qtd > 0).sort(ordenar));
  const totalMat = $derived(materiais.reduce((a, x) => a + x.c.valor, 0));
  // grava o acompanhamento da compra direto da lista
  async function marcar(tabela, m, campos) {
    await salvarRegistro(tabela, { ...$state.snapshot(m), ...campos });
  }
  const classe = (s) => (s === "Atrasado" ? "ruim" : s === "Pedir já" ? "alerta" : "ok");
</script>

<div class="tela rolar">
  <div class="painel">
    <div class="barra-ferramentas">
      <h3>Materiais a comprar</h3>
      <label><input type="checkbox" bind:checked={soCriticos} /> só itens críticos</label>
      <span class="espaco"></span><span class="dica">Total {moeda(totalMat)} · ordem: data-limite do pedido</span>
    </div>
    <table>
      <thead><tr><th>Código</th><th>Descrição</th><th>Qtd</th><th>Un</th><th>Valor</th><th>Necessário em</th>
        <th>Lead time</th><th>Pedir até</th><th>Situação</th><th>Pedido em</th><th>Recebido</th><th>Fornecedor / obs.</th></tr></thead>
      <tbody>
        {#each materiais as { m, c } (m.id)}
          <tr class:recebido={m.recebido}><td>{m.codigo}{m.critico ? " ★" : ""}</td><td class="t">{m.descricao}</td><td class="n">{num(c.qtd, 1)}</td>
            <td>{m.un}</td><td class="n">{moeda(c.valor)}</td><td>{data(c.necessario)}</td><td class="n">{m.lead} d.u.</td>
            <td><b>{data(c.pedir_ate)}</b></td><td class={m.recebido ? "ok" : m.pedido_em ? "" : classe(c.situacao)}>
              {m.recebido ? "Recebido" : m.pedido_em ? "Pedido" : c.situacao}</td>
            <td><input type="date" value={m.pedido_em ?? ""} onchange={(e) => marcar(T.materiais, m, { pedido_em: e.currentTarget.value || null })} /></td>
            <td><input type="checkbox" checked={m.recebido}
                       onchange={(e) => marcar(T.materiais, m, { recebido: e.currentTarget.checked, recebido_em: e.currentTarget.checked ? hojeIso() : null })} />
              {data(m.recebido_em)}</td>
            <td class="t">{m.obs}</td></tr>
        {:else}<tr><td colspan="12" class="vazio">Nenhum material usado nas composições.</td></tr>{/each}
      </tbody>
    </table>
  </div>
  <div class="painel">
    <div class="barra-ferramentas"><h3>Serviços de terceiros a contratar</h3></div>
    <table>
      <thead><tr><th>Código</th><th>Serviço</th><th>Qtd</th><th>Un</th><th>Valor</th><th>Necessário em</th>
        <th>Lead time</th><th>Contratar até</th><th>Situação</th><th>Contratado</th><th>Fornecedor / obs.</th></tr></thead>
      <tbody>
        {#each terceiros as { m, c } (m.id)}
          <tr class:recebido={m.contratado}><td>{m.codigo}</td><td class="t">{m.servico}</td><td class="n">{num(c.qtd, 1)}</td><td>{m.un}</td>
            <td class="n">{moeda(c.valor)}</td><td>{data(c.necessario)}</td><td class="n">{m.lead} d.u.</td>
            <td><b>{data(c.pedir_ate)}</b></td><td class={m.contratado ? "ok" : classe(c.situacao)}>{m.contratado ? "Contratado" : c.situacao}</td>
            <td><input type="checkbox" checked={m.contratado}
                       onchange={(e) => marcar(T.terceiros, m, { contratado: e.currentTarget.checked, contratado_em: e.currentTarget.checked ? hojeIso() : null })} />
              {data(m.contratado_em)}</td>
            <td class="t">{m.obs}</td></tr>
        {:else}<tr><td colspan="11" class="vazio">Nenhum serviço de terceiro usado.</td></tr>{/each}
      </tbody>
    </table>
  </div>
  <p class="dica">“Pedir já” = data-limite em até 10 dias; “Atrasado” = data-limite já passou. ★ = item crítico.
    Necessário em = início da primeira sub-etapa que usa o item.</p>
</div>

<style>
  table { border-collapse: collapse; width: 100%; font-size: 12px; }
  th { background: #e9edf2; text-align: left; padding: 6px 8px; position: sticky; top: 0; }
  td { padding: 4px 8px; border-bottom: 1px solid #edf0f3; white-space: nowrap; }
  td.t { white-space: normal; }
  td.n { text-align: right; }
  .vazio { text-align: center; color: var(--texto-2); padding: 16px; }
  label { display: flex; gap: 4px; align-items: center; font-size: 12px; }
  p { margin: 0; }
  tr.recebido td { color: #6b7280; }
  input[type="date"] { border: 1px solid var(--borda); border-radius: 4px; padding: 1px 3px; font-size: 11px; }
</style>
