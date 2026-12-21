<!--
  Janela principal: barra superior (arquivo, desfazer/refazer), menu lateral e a tela ativa.
-->
<script>
  import { onMount } from "svelte";
  import { app, novoProjeto, abrirProjeto, salvarComo, fecharProjeto, desfazer, refazer, arquivoInicial,
    importarXml, exportarXml }
    from "./lib/estado.svelte.js";
  import { nomeArquivo } from "./lib/formato.js";
  import Inicio from "./telas/Inicio.svelte";
  import Painel from "./telas/Painel.svelte";
  import Eap from "./telas/Eap.svelte";
  import Servicos from "./telas/Servicos.svelte";
  import Cadastros from "./telas/Cadastros.svelte";
  import Equipe from "./telas/Equipe.svelte";
  import Compras from "./telas/Compras.svelte";
  import Resumo from "./telas/Resumo.svelte";
  import Premissas from "./telas/Premissas.svelte";
  import Avisos from "./telas/Avisos.svelte";
  import Tarefas from "./telas/Tarefas.svelte";
  import PreRequisitos from "./telas/PreRequisitos.svelte";
  import Ferramentas from "./telas/Ferramentas.svelte";
  import Pessoas from "./telas/Pessoas.svelte";
  import Apontamentos from "./telas/Apontamentos.svelte";
  import Acompanhamento from "./telas/Acompanhamento.svelte";
  import GanttInterativo from "./telas/GanttInterativo.svelte";
  import Rede from "./telas/Rede.svelte";
  import Calendario from "./telas/Calendario.svelte";
  import UsoRecursos from "./telas/UsoRecursos.svelte";
  import Relatorios from "./telas/Relatorios.svelte";

  // menu lateral agrupado: planejamento (orçar e programar), execução (fazer e medir) e configuração
  const TELAS = [
    { grupo: "Planejamento" },
    { id: "painel", nome: "Painel", icone: "◧", comp: Painel },
    { id: "eap", nome: "EAP e cronograma", icone: "▤", comp: Eap },
    { id: "servicos", nome: "Serviços e composições", icone: "☰", comp: Servicos },
    { id: "cadastros", nome: "Cadastros de insumos", icone: "▦", comp: Cadastros },
    { id: "equipe", nome: "Equipe e máquinas", icone: "♟", comp: Equipe },
    { id: "compras", nome: "Compras", icone: "⇣", comp: Compras },
    { id: "resumo", nome: "Resumo e preço", icone: "Σ", comp: Resumo },
    { grupo: "Cronograma" },
    { id: "gantt", nome: "Gantt", icone: "▬", comp: GanttInterativo },
    { id: "rede", nome: "Diagrama de rede", icone: "⧉", comp: Rede },
    { id: "recursos", nome: "Uso de recursos", icone: "▥", comp: UsoRecursos },
    { id: "calendario", nome: "Calendário", icone: "▦", comp: Calendario },
    { id: "relatorios", nome: "Relatórios", icone: "🖶", comp: Relatorios },
    { grupo: "Execução" },
    { id: "tarefas", nome: "Tarefas", icone: "☑", comp: Tarefas },
    { id: "prereq", nome: "Pré-requisitos", icone: "⚑", comp: PreRequisitos },
    { id: "ferramentas", nome: "Ferramentas", icone: "⚒", comp: Ferramentas },
    { id: "pessoas", nome: "Pessoas, qualificações e EPIs", icone: "☺", comp: Pessoas },
    { id: "apontamentos", nome: "Apontamentos", icone: "✎", comp: Apontamentos },
    { id: "acompanhamento", nome: "Planejado x realizado", icone: "↗", comp: Acompanhamento },
    { grupo: "Configuração" },
    { id: "premissas", nome: "Premissas", icone: "⚙", comp: Premissas },
    { id: "avisos", nome: "Avisos", icone: "⚠", comp: Avisos },
  ];
  const Atual = $derived(TELAS.find((t) => t.id === app.tela)?.comp ?? Painel);
  const nAvisos = $derived.by(() => {
    const r = app.estado?.resultado;
    if (!r) return 0;
    return r.avisos.length + r.eap.reduce((a, e) => a + e.avisos.length, 0);
  });
  const nBloq = $derived(app.estado?.resultado.execucao.resumo.bloqueadas ?? 0);
  let menuNovo = $state(false);

  // atalhos de teclado: Ctrl+Z / Ctrl+Y fora de campos de texto
  function teclado(e) {
    const emCampo = ["INPUT", "SELECT", "TEXTAREA"].includes(document.activeElement?.tagName);
    if (!app.estado || emCampo || !(e.ctrlKey || e.metaKey)) return;
    if (e.key.toLowerCase() === "z" && !e.shiftKey) { e.preventDefault(); desfazer(); }
    if (e.key.toLowerCase() === "y" || (e.key.toLowerCase() === "z" && e.shiftKey)) { e.preventDefault(); refazer(); }
  }

  onMount(async () => {
    const inicial = await arquivoInicial();
    if (inicial) abrirProjeto(inicial);
  });
</script>

<svelte:window onkeydown={teclado} onclick={() => (menuNovo = false)} />

<div class="janela">
  <header>
    <div class="marca"><span class="logo">EC</span>Eng Custos</div>
    <div class="arquivo">
      <div class="menu">
        <button onclick={(e) => { e.stopPropagation(); menuNovo = !menuNovo; }}>Novo ▾</button>
        {#if menuNovo}
          <div class="lista">
            <button onclick={() => novoProjeto("branco")}>Projeto em branco</button>
            <button onclick={() => novoProjeto("exemplo")}>A partir do exemplo (elevador)</button>
            <button onclick={importarXml}>Importar do MS Project (XML)…</button>
          </div>
        {/if}
      </div>
      <button onclick={() => abrirProjeto()}>Abrir…</button>
      <button disabled={!app.estado} onclick={salvarComo}>Salvar cópia…</button>
      <button disabled={!app.estado} onclick={exportarXml} title="Abre no MS Project, Eng Project ou ProjectLibre">Exportar XML…</button>
      <span class="sep"></span>
      <button disabled={!app.estado?.pode_desfazer} onclick={desfazer} title="Desfazer (Ctrl+Z)">↶ Desfazer</button>
      <button disabled={!app.estado?.pode_refazer} onclick={refazer} title="Refazer (Ctrl+Y)">↷ Refazer</button>
    </div>
    {#if app.estado}
      <div class="doc">
        <strong>{app.estado.projeto.config.nome}</strong>
        <span>{nomeArquivo(app.estado.caminho)} · salvo automaticamente {app.salvoEm?.toLocaleTimeString("pt-BR") ?? ""}</span>
      </div>
      <button class="fechar" onclick={fecharProjeto} title="Fechar projeto">✕</button>
    {/if}
  </header>

  {#if app.erro}
    <div class="erro" role="alert">{app.erro}<button class="pequeno" onclick={() => (app.erro = "")}>OK</button></div>
  {/if}

  {#if app.aviso}
    <div class="info" role="status">{app.aviso}<button class="pequeno" onclick={() => (app.aviso = "")}>OK</button></div>
  {/if}

  {#if app.estado}
    <div class="corpo">
      <nav>
        {#each TELAS as t}
          {#if t.grupo}
            <div class="grupo">{t.grupo}</div>
          {:else}
            <button class:ativa={app.tela === t.id} onclick={() => (app.tela = t.id)}>
              <span class="ic">{t.icone}</span>{t.nome}
              {#if t.id === "avisos" && nAvisos > 0}<span class="badge">{nAvisos}</span>{/if}
              {#if t.id === "tarefas" && nBloq > 0}<span class="badge" title="tarefas bloqueadas">{nBloq}</span>{/if}
            </button>
          {/if}
        {/each}
      </nav>
      <main><Atual /></main>
    </div>
  {:else}
    <Inicio />
  {/if}
</div>

<style>
  .janela { height: 100%; display: flex; flex-direction: column; }
  header { background: var(--barra); color: #e6ebf2; display: flex; align-items: center; gap: 14px; padding: 6px 12px; }
  .marca { font-weight: 700; font-size: 15px; display: flex; align-items: center; gap: 8px; letter-spacing: 0.02em; }
  .logo { background: var(--destaque); color: #fff; border-radius: 5px; padding: 3px 5px; font-size: 12px; }
  .arquivo { display: flex; gap: 6px; align-items: center; }
  header button { background: #263247; border-color: #34425a; color: #dfe6ef; }
  header button:hover:not(:disabled) { background: #2f3d55; color: #fff; border-color: var(--destaque); }
  .sep { width: 1px; height: 20px; background: #34425a; margin: 0 4px; }
  .menu { position: relative; }
  .menu .lista { position: absolute; top: 32px; left: 0; z-index: 20; background: #263247; border: 1px solid #34425a;
    border-radius: 6px; padding: 4px; display: flex; flex-direction: column; min-width: 240px; box-shadow: 0 8px 20px #0005; }
  .menu .lista button { border: none; justify-content: flex-start; }
  .doc { margin-left: auto; text-align: right; line-height: 1.2; }
  .doc span { display: block; font-size: 11px; color: #9aa6b8; }
  .fechar { padding: 4px 8px; }
  .erro { background: #fde8e8; color: #8d1f1f; padding: 6px 12px; display: flex; gap: 10px; align-items: center;
    border-bottom: 1px solid #f3b4b4; }
  .info { background: #e3f6ee; color: #0d5c3f; padding: 6px 12px; display: flex; gap: 10px; align-items: center;
    border-bottom: 1px solid #a9dcc6; }
  .corpo { flex: 1; display: flex; min-height: 0; }
  .grupo { color: #7f8ba0; font-size: 10px; text-transform: uppercase; letter-spacing: 0.08em; padding: 10px 10px 4px; }
  nav { width: 228px; overflow-y: auto; background: var(--lateral); padding: 8px 6px; display: flex; flex-direction: column; gap: 2px; }
  nav button { background: transparent; border: none; color: var(--lateral-texto); justify-content: flex-start;
    padding: 8px 10px; border-radius: 5px; text-align: left; }
  nav button:hover { background: #26324a; color: #fff; }
  nav button.ativa { background: #2b3953; color: #fff; box-shadow: inset 3px 0 0 var(--destaque); }
  .ic { width: 18px; text-align: center; opacity: 0.85; }
  .badge { margin-left: auto; background: var(--destaque-2); color: #1d2430; border-radius: 9px; padding: 0 6px;
    font-size: 11px; font-weight: 700; }
  main { flex: 1; min-width: 0; overflow: hidden; }
</style>
