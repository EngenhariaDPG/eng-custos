<!-- Avisos do cálculo: códigos inexistentes, expressões inválidas, ciclos de predecessoras etc. -->
<script>
  import { app } from "../lib/estado.svelte.js";

  const p = $derived(app.estado.projeto);
  const r = $derived(app.estado.resultado);
  const daEap = $derived(p.eap.flatMap((e, i) => r.eap[i].avisos.map((a) => `EAP ${e.codigo}: ${a}`)));
  const todos = $derived([...daEap, ...r.avisos]);
</script>

<div class="tela rolar">
  <div class="painel caixa">
    <h2>Avisos ({todos.length})</h2>
    {#if todos.length}
      <ul>{#each todos as a}<li>⚠ {a}</li>{/each}</ul>
    {:else}
      <p class="ok">Nenhum problema encontrado: todos os códigos, expressões e predecessoras estão coerentes.</p>
    {/if}
  </div>
</div>

<style>
  .caixa { padding: 14px 16px; display: flex; flex-direction: column; gap: 10px; }
  ul { margin: 0; padding-left: 0; list-style: none; display: flex; flex-direction: column; gap: 4px; }
  li { background: var(--aviso-fundo); padding: 6px 10px; border-radius: 4px; }
</style>
