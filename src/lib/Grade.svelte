<!--
  Grade editável genérica (o "coração" das telas de cadastro).

  Cada coluna é descrita por um objeto:
    { campo, titulo, largura, tipo, casas, opcoes, editavel, valor, classe, dica }
  - campo:    nome do campo no registro (colunas editáveis gravam nele);
  - tipo:     texto | numero | inteiro | moeda | moeda0 | pct | data | bool | lista | expr;
  - opcoes:   para "lista": array de textos ou de { valor, rotulo }, ou função (linha) => array;
  - editavel: false para colunas calculadas (fundo cinza). Padrão: true quando há `campo` e não há `valor`;
  - valor:    função (linha) => valor exibido (colunas calculadas);
  - classe:   função (linha) => classe CSS extra da célula.

  Ao sair de uma célula alterada (Enter, Tab ou clique fora) o registro inteiro é enviado ao backend,
  que grava o arquivo e devolve o projeto recalculado.
-->
<script>
  import { salvarRegistro, excluirRegistros, moverRegistro, duplicarRegistro } from "./estado.svelte.js";
  import { formatar, interpretar } from "./formato.js";

  let {
    tabela,                       // nome da lista no backend (T.materiais etc.)
    linhas = [],                  // registros (com o resultado em `_c`)
    colunas = [],
    novo = null,                  // () => registro novo (sem isso, não mostra "Adicionar")
    selecionado = $bindable(null),
    classeLinha = null,           // (linha) => classe CSS da linha
    titulo = "",
    ferramentas = null,           // snippet com botões extras na barra
    rodape = null,                // snippet abaixo da grade (totais)
    podeMover = true,
    vazio = "Nenhum registro. Use “Adicionar”.",
  } = $props();

  let marcados = $state([]);

  const editavel = (c) => c.editavel ?? (!!c.campo && !c.valor);
  const valorDe = (l, c) => (c.valor ? c.valor(l) : l[c.campo]);
  const opcoesDe = (l, c) => {
    const o = typeof c.opcoes === "function" ? c.opcoes(l) : c.opcoes ?? [];
    return o.map((x) => (typeof x === "object" ? x : { valor: x, rotulo: x }));
  };

  /** Grava a célula se o valor mudou. */
  async function gravar(l, c, texto) {
    const v = interpretar(texto, c.tipo === "lista" || c.tipo === "expr" ? "texto" : c.tipo);
    if (v === undefined) {
      // valor inválido: volta ao valor gravado
      selecionado = { ...l };
      return;
    }
    if (l[c.campo] === v) return;
    const { _c, ...registro } = l;
    await salvarRegistro(tabela, { ...registro, [c.campo]: v });
  }

  function tecla(e) {
    if (e.key === "Enter") e.currentTarget.blur();
    if (e.key === "Escape") {
      e.currentTarget.value = e.currentTarget.defaultValue;
      e.currentTarget.blur();
    }
  }

  function clicarLinha(e, l) {
    selecionado = l;
    if (e.ctrlKey || e.metaKey) {
      marcados = marcados.includes(l.id) ? marcados.filter((i) => i !== l.id) : [...marcados, l.id];
    } else if (e.target.closest(".num")) {
      marcados = [l.id];
    }
  }

  async function adicionar() {
    if (!novo) return;
    await salvarRegistro(tabela, novo(), selecionado?.id ?? null);
  }

  async function excluir() {
    const ids = marcados.length ? marcados : selecionado ? [selecionado.id] : [];
    await excluirRegistros(tabela, ids);
    marcados = [];
    selecionado = null;
  }
</script>

<div class="grade painel">
  <div class="barra-ferramentas">
    {#if titulo}<h3>{titulo}</h3>{/if}
    {#if novo}<button class="primario pequeno" onclick={adicionar} title="Adiciona abaixo da linha selecionada">+ Adicionar</button>{/if}
    <button class="pequeno" disabled={!selecionado} onclick={() => duplicarRegistro(tabela, selecionado.id)}>Duplicar</button>
    {#if podeMover}
      <button class="pequeno" disabled={!selecionado} onclick={() => moverRegistro(tabela, selecionado.id, -1)} title="Mover para cima">▲</button>
      <button class="pequeno" disabled={!selecionado} onclick={() => moverRegistro(tabela, selecionado.id, 1)} title="Mover para baixo">▼</button>
    {/if}
    <button class="pequeno perigo" disabled={!selecionado && !marcados.length} onclick={excluir}>
      Excluir{marcados.length > 1 ? ` (${marcados.length})` : ""}
    </button>
    {@render ferramentas?.()}
    <span class="espaco"></span>
    <span class="dica">{linhas.length} linha(s) · Ctrl+clique seleciona várias</span>
  </div>
  <div class="corpo">
    <table>
      <thead>
        <tr>
          <th class="num">#</th>
          {#each colunas as c}
            <th style:min-width={c.largura ? c.largura + "px" : null} style:width={c.largura ? c.largura + "px" : null}
                class:entrada={editavel(c)} title={c.dica ?? ""}>{c.titulo}</th>
          {/each}
        </tr>
      </thead>
      <tbody>
        {#each linhas as l, i (l.id)}
          <tr class={classeLinha?.(l) ?? ""} class:sel={selecionado?.id === l.id} class:marcada={marcados.includes(l.id)}
              onmousedown={(e) => clicarLinha(e, l)}>
            <td class="num">{i + 1}</td>
            {#each colunas as c}
              {@const v = valorDe(l, c)}
              <td class="{c.tipo ?? 'texto'} {c.classe?.(l) ?? ''}" class:calc={!editavel(c)}>
                {#if !editavel(c)}
                  <span title={typeof v === "string" ? v : ""}>{formatar(v, c.tipo, c.casas)}</span>
                {:else if c.tipo === "bool"}
                  <input type="checkbox" checked={!!v} onchange={(e) => gravar(l, c, e.currentTarget.checked)} />
                {:else if c.tipo === "lista"}
                  <select value={v ?? ""} onchange={(e) => gravar(l, c, e.currentTarget.value)}>
                    {#if !opcoesDe(l, c).some((o) => o.valor === v)}<option value={v ?? ""}>{v ?? ""}</option>{/if}
                    {#each opcoesDe(l, c) as o}<option value={o.valor}>{o.rotulo}</option>{/each}
                  </select>
                {:else}
                  <input value={formatar(v, c.tipo, c.casas)} onkeydown={tecla}
                         onchange={(e) => gravar(l, c, e.currentTarget.value)} spellcheck="false" />
                {/if}
              </td>
            {/each}
          </tr>
        {:else}
          <tr><td class="vazio" colspan={colunas.length + 1}>{vazio}</td></tr>
        {/each}
      </tbody>
    </table>
  </div>
  {@render rodape?.()}
</div>

<style>
  .grade { display: flex; flex-direction: column; min-height: 0; height: 100%; }
  .corpo { overflow: auto; flex: 1; min-height: 0; }
  table { border-collapse: separate; border-spacing: 0; width: max-content; min-width: 100%; }
  th {
    position: sticky; top: 0; z-index: 2; background: #e9edf2; border-bottom: 1px solid var(--borda-forte);
    border-right: 1px solid var(--borda); padding: 5px 6px; font-weight: 600; font-size: 12px; text-align: left;
    white-space: normal; line-height: 1.15; vertical-align: bottom;
  }
  th.entrada { background: #dfe8f6; }
  td { border-bottom: 1px solid #e8ebf0; border-right: 1px solid #eef0f3; padding: 0; height: 26px; white-space: nowrap; }
  td.calc { background: var(--calc-fundo); padding: 0 6px; color: #2a313c; max-width: 360px; overflow: hidden; text-overflow: ellipsis; }
  td.numero, td.inteiro, td.moeda, td.moeda0, td.pct { text-align: right; }
  td input, td select {
    width: 100%; height: 25px; border: 1px solid transparent; background: transparent; padding: 0 6px;
    color: var(--entrada); outline: none;
  }
  td.numero input, td.inteiro input, td.moeda input, td.moeda0 input, td.pct input { text-align: right; }
  td input:focus, td select:focus { border-color: var(--destaque); background: #fff; }
  td input[type="checkbox"] { width: auto; height: auto; margin: 0 8px; }
  .num { position: sticky; left: 0; z-index: 1; background: #f0f2f5; color: #8a93a2; text-align: right; padding: 0 6px;
    width: 34px; min-width: 34px; font-size: 11px; cursor: pointer; }
  th.num { z-index: 3; }
  tr.sel td { background-color: var(--sel); }
  tr.sel td.calc { background-color: #c9e3fb; }
  tr.marcada td.num { background: var(--destaque); color: #fff; }
  tr.etapa td { font-weight: 600; background-color: var(--etapa-fundo); }
  tr.etapa td input { font-weight: 600; }
  td.erro, td.erro input { color: var(--perigo) !important; font-weight: 600; }
  .vazio { padding: 20px; color: var(--texto-2); text-align: center; }
</style>
