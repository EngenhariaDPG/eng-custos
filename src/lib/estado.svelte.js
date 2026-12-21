// Estado da interface e chamadas ao backend Rust (Tauri).
//
// Toda operação devolve o "Estado" completo: { caminho, projeto, resultado, pode_desfazer, pode_refazer }.
// O backend grava o arquivo .engcusto e recalcula tudo a cada alteração, então a interface só
// precisa substituir `app.estado` pelo que voltou.

import { invoke } from "@tauri-apps/api/core";
import { open, save, ask } from "@tauri-apps/plugin-dialog";

export const app = $state({
  estado: null,      // Estado devolvido pelo backend (null = nenhum projeto aberto)
  tela: "painel",    // tela ativa
  erro: "",          // última mensagem de erro
  aviso: "",         // mensagem informativa (ex.: exportação concluída)
  salvoEm: null,     // hora do último salvamento automático
});

/** Nomes das listas (iguais ao enum `Tabela` do Rust). */
export const T = {
  parametros: "parametros", feriados: "feriados", eap: "eap", servicos: "servicos",
  composicoes: "composicoes", materiais: "materiais", consumiveis: "consumiveis",
  mao_obra: "mao_obra", equipamentos: "equipamentos", terceiros: "terceiros",
  ferramentas: "ferramentas", qualificacoes: "qualificacoes", epis: "epis", pessoas: "pessoas",
  pessoa_qualificacoes: "pessoa_qualificacoes", requisitos: "requisitos", pre_requisitos: "pre_requisitos",
  apontamentos: "apontamentos",
};

export const TIPOS = ["Material", "Consumível", "Mão de obra", "Equipamento", "Terceiro"];
export const CATEGORIAS = ["Aço", "Comprado", "Elétrico", "Fixação", "Ferramental", "Outros"];
/** Status que o usuário escolhe; "Bloqueado" e "Liberado" são calculados pelo app. */
export const STATUS = ["Não iniciado", "Em andamento", "Pausado", "Concluído"];
export const TIPOS_FERRAMENTA = ["Ferramenta manual", "Ferramenta elétrica", "Instrumento de medição",
  "Dispositivo/gabarito", "Içamento", "Outro"];
export const TIPOS_PRE_REQ = ["Documento", "Aprovação", "Liberação de área", "Material", "Informação", "Outro"];
export const TIPOS_REQUISITO = ["Ferramenta", "Qualificação", "EPI"];
/** Restrições de data (iguais às do MS Project). */
export const RESTRICOES = ["O mais cedo possível", "Não iniciar antes de", "Iniciar em", "Terminar em", "Não terminar depois de"];
export const DIAS_SEMANA = ["Seg", "Ter", "Qua", "Qui", "Sex", "Sáb", "Dom"];
/** Data de hoje no formato do backend (AAAA-MM-DD). */
export const hojeIso = () => new Date(Date.now() - new Date().getTimezoneOffset() * 60000).toISOString().slice(0, 10);

const FILTRO = [{ name: "Projeto Eng Custos", extensions: ["engcusto"] }];

/** Chama um comando do backend que devolve o Estado. */
async function chamar(cmd, args = {}) {
  try {
    const e = await invoke(cmd, args);
    if (e) {
      app.estado = e;
      app.salvoEm = new Date();
    }
    app.erro = "";
    return true;
  } catch (err) {
    app.erro = String(err);
    // força a interface a redesenhar com os valores gravados (descarta o que foi digitado)
    if (app.estado) app.estado = { ...app.estado };
    return false;
  }
}

// ---- arquivo ----
export async function novoProjeto(modelo) {
  const caminho = await save({
    title: modelo === "exemplo" ? "Salvar o projeto de exemplo como" : "Criar projeto",
    defaultPath: modelo === "exemplo" ? "Exemplo elevador.engcusto" : "Novo projeto.engcusto",
    filters: FILTRO,
  });
  if (!caminho) return;
  if (await chamar("novo_projeto", { caminho, modelo })) app.tela = "painel";
}

export async function abrirProjeto(caminho = null) {
  caminho ??= await open({ title: "Abrir projeto", multiple: false, filters: FILTRO });
  if (!caminho) return;
  if (await chamar("abrir_projeto", { caminho })) app.tela = "painel";
}

export async function salvarComo() {
  const caminho = await save({ title: "Salvar uma cópia como", defaultPath: "Cópia.engcusto", filters: FILTRO });
  if (caminho) await chamar("salvar_como", { caminho });
}

export async function fecharProjeto() {
  await invoke("fechar_projeto");
  app.estado = null;
}

export const recentes = () => invoke("recentes");
export const arquivoInicial = () => invoke("arquivo_inicial");
export const desfazer = () => chamar("desfazer");
export const refazer = () => chamar("refazer");

// ---- MS Project (XML) ----
const FILTRO_XML = [{ name: "XML do MS Project", extensions: ["xml"] }];

export async function importarXml() {
  const caminho_xml = await open({ title: "Importar cronograma do MS Project (XML)", multiple: false, filters: FILTRO_XML });
  if (!caminho_xml) return;
  const base = String(caminho_xml).replace(/\.xml$/i, "");
  const caminho_novo = await save({ title: "Salvar o projeto importado como", defaultPath: base + ".engcusto", filters: FILTRO });
  if (!caminho_novo) return;
  if (await chamar("importar_xml", { caminhoXml: caminho_xml, caminhoNovo: caminho_novo })) app.tela = "gantt";
}

export async function exportarXml() {
  const nome = (app.estado?.projeto.config.nome || "Cronograma") + ".xml";
  const caminho = await save({ title: "Exportar para o MS Project (XML)", defaultPath: nome, filters: FILTRO_XML });
  if (!caminho) return;
  try {
    await invoke("exportar_xml", { caminho });
    app.erro = "";
    app.aviso = "Cronograma exportado: " + caminho;
  } catch (err) {
    app.erro = String(err);
  }
}

// ---- cronograma (Gantt) ----
/** Arrastar (inicio) ou esticar (fim) a barra de uma tarefa. Datas "AAAA-MM-DD". */
export const ajustarTarefa = (codigo, { inicio = null, fim = null, inicioAtual = null }) =>
  chamar("ajustar_tarefa", { codigo, inicio, fim, inicioAtual });
export const vincular = (codigos) => chamar("vincular", { codigos });
export const desvincular = (codigos) => chamar("desvincular", { codigos });
export const nivelarRecursos = () => chamar("nivelar_recursos");
export const limparNivelamento = () => chamar("limpar_nivelamento");

// ---- edição ----
export const salvarRegistro = (tabela, registro, apos = null) =>
  chamar("salvar_registro", { tabela, registro: $state.snapshot(registro), apos });
export const duplicarRegistro = (tabela, id) => chamar("duplicar_registro", { tabela, id });
export const moverRegistro = (tabela, id, delta) => chamar("mover_registro", { tabela, id, delta });
export const salvarConfig = (config) => chamar("salvar_config", { config: $state.snapshot(config) });
export const limparLinhaBase = () => chamar("limpar_linha_base");

export async function salvarLinhaBase() {
  const existe = !!app.estado?.projeto.config.linha_base_em;
  if (existe && !(await ask("Substituir a linha de base atual pelo planejamento de hoje?", { title: "Linha de base", kind: "warning" })))
    return;
  await chamar("salvar_linha_base");
}

/** Opções de código para listas, a partir de um cadastro: [{ valor, rotulo }]. */
export const opcoes = (lista, campoDesc, campoCod = "codigo") =>
  [{ valor: "", rotulo: "" }, ...(lista ?? []).map((x) => ({ valor: x[campoCod], rotulo: `${x[campoCod]} – ${x[campoDesc]}` }))];

export async function excluirRegistros(tabela, ids, descricao = "") {
  if (!ids.length) return;
  const ok = await ask(
    `Excluir ${ids.length === 1 ? "o registro" : ids.length + " registros"}${descricao ? " " + descricao : ""}?\n` +
      "Você pode desfazer com Ctrl+Z.",
    { title: "Excluir", kind: "warning" },
  );
  if (ok) await chamar("excluir_registros", { tabela, ids });
}

// ---- ajudas de leitura ----

/** Junta cada registro do projeto com o seu resultado calculado (mesma posição nas listas). */
export function comCalculo(lista, calc) {
  return (lista ?? []).map((r, i) => ({ ...r, _c: calc?.[i] ?? {} }));
}

/** Próximo código livre com prefixo e número de dígitos (ex.: M050). */
export function proximoCodigo(lista, prefixo, digitos = 3, campo = "codigo") {
  const usados = new Set(lista.map((x) => x[campo]));
  let n = lista.length + 1;
  const montar = (k) => prefixo + String(k).padStart(digitos, "0");
  // começa depois do maior número já usado com esse prefixo
  for (const x of lista) {
    const m = String(x[campo] ?? "").match(new RegExp("^" + prefixo + "(\\d+)$"));
    if (m) n = Math.max(n, Number(m[1]) + 1);
  }
  while (usados.has(montar(n))) n++;
  return montar(n);
}
