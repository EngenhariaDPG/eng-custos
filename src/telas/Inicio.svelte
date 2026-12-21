<!-- Tela inicial (nenhum projeto aberto): novo, abrir e recentes. -->
<script>
  import { onMount } from "svelte";
  import { novoProjeto, abrirProjeto, recentes, importarXml } from "../lib/estado.svelte.js";
  import { nomeArquivo } from "../lib/formato.js";

  let lista = $state([]);
  onMount(async () => (lista = await recentes()));
</script>

<div class="inicio">
  <div class="cartao painel">
    <h1><span class="logo">EC</span> Eng Custos</h1>
    <p class="dica">Custo e PCP de projetos de fabricação — etapas, sub-etapas, serviços, composições de insumos,
      máquinas, cronograma e preço. Cada projeto é um arquivo <code>.engcusto</code>.</p>
    <div class="acoes">
      <button class="primario" onclick={() => novoProjeto("branco")}>Novo projeto em branco</button>
      <button onclick={() => novoProjeto("exemplo")}>Novo a partir do exemplo (elevador de cremalheira)</button>
      <button onclick={() => abrirProjeto()}>Abrir projeto…</button>
      <button onclick={importarXml}>Importar cronograma do MS Project (XML)…</button>
    </div>
    {#if lista.length}
      <h3>Recentes</h3>
      <ul>
        {#each lista as c}
          <li><button class="recente" onclick={() => abrirProjeto(c)} title={c}>
            <strong>{nomeArquivo(c)}</strong><span>{c}</span></button></li>
        {/each}
      </ul>
    {/if}
  </div>
</div>

<style>
  .inicio { flex: 1; display: grid; place-items: center; padding: 20px; }
  .cartao { width: min(720px, 100%); padding: 28px; display: flex; flex-direction: column; gap: 14px; }
  h1 { display: flex; align-items: center; gap: 10px; font-size: 24px; }
  .logo { background: var(--destaque); color: #fff; border-radius: 6px; padding: 4px 7px; font-size: 16px; }
  .acoes { display: flex; flex-direction: column; gap: 8px; }
  .acoes button { justify-content: center; padding: 10px; }
  ul { list-style: none; padding: 0; margin: 0; display: flex; flex-direction: column; gap: 4px; }
  .recente { width: 100%; justify-content: flex-start; flex-direction: column; align-items: flex-start; gap: 0; }
  .recente span { font-size: 11px; color: var(--texto-2); }
</style>
