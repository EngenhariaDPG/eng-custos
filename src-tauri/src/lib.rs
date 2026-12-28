//! Aplicativo desktop Eng Custos (Tauri 2).
//!
//! Esta camada só faz a ponte entre a interface e o `custos-core`:
//! - guarda o documento aberto (caminho do arquivo + projeto) e o histórico para desfazer/refazer;
//! - a cada edição grava o arquivo `.engcusto` (salvamento automático) e recalcula tudo;
//! - devolve para a interface o [`Estado`] completo (projeto + resultado do cálculo).

mod documento;

use std::sync::Mutex;

use chrono::NaiveDate;
use custos_core::{Config, Tabela};
use documento::{Documento, Estado};
use serde_json::Value;
use tauri::{Manager, State};

/// Estado global do app (um documento aberto por janela).
pub struct App {
    doc: Mutex<Option<Documento>>,
    /// Arquivo recebido pela linha de comando (duplo clique num .engcusto).
    arquivo_inicial: Mutex<Option<String>>,
}

type Res<T> = Result<T, String>;

/// Executa uma alteração no documento aberto e devolve o novo estado.
fn alterar(app: &State<App>, f: impl FnOnce(&mut Documento) -> Res<()>) -> Res<Estado> {
    let mut g = app.doc.lock().map_err(|_| "estado bloqueado".to_string())?;
    let doc = g.as_mut().ok_or("Nenhum projeto aberto")?;
    doc.lembrar();
    if let Err(e) = f(doc) {
        doc.descartar_lembranca();
        return Err(e);
    }
    doc.gravar()?;
    Ok(doc.estado())
}

#[tauri::command]
fn novo_projeto(app: State<App>, caminho: String, modelo: String) -> Res<Estado> {
    let doc = Documento::novo(&caminho, &modelo)?;
    let estado = doc.estado();
    documento::lembrar_recente(&caminho);
    *app.doc.lock().unwrap() = Some(doc);
    Ok(estado)
}

#[tauri::command]
fn abrir_projeto(app: State<App>, caminho: String) -> Res<Estado> {
    let doc = Documento::abrir(&caminho)?;
    let estado = doc.estado();
    documento::lembrar_recente(&caminho);
    *app.doc.lock().unwrap() = Some(doc);
    Ok(estado)
}

#[tauri::command]
fn salvar_como(app: State<App>, caminho: String) -> Res<Estado> {
    let mut g = app.doc.lock().unwrap();
    let doc = g.as_mut().ok_or("Nenhum projeto aberto")?;
    doc.salvar_como(&caminho)?;
    documento::lembrar_recente(&caminho);
    Ok(doc.estado())
}

#[tauri::command]
fn fechar_projeto(app: State<App>) {
    *app.doc.lock().unwrap() = None;
}

#[tauri::command]
fn estado_atual(app: State<App>) -> Option<Estado> {
    app.doc.lock().unwrap().as_ref().map(|d| d.estado())
}

/// Recalcula sem alterar (ex.: virada do dia para a situação das compras).
#[tauri::command]
fn recalcular(app: State<App>) -> Res<Estado> {
    app.doc.lock().unwrap().as_ref().map(|d| d.estado()).ok_or_else(|| "Nenhum projeto aberto".into())
}

#[tauri::command]
fn salvar_registro(app: State<App>, tabela: Tabela, registro: Value, apos: Option<i64>) -> Res<Estado> {
    alterar(&app, |d| d.projeto.salvar_registro(tabela, registro, apos).map(|_| ()).map_err(|e| e.to_string()))
}

#[tauri::command]
fn excluir_registros(app: State<App>, tabela: Tabela, ids: Vec<i64>) -> Res<Estado> {
    alterar(&app, |d| {
        d.projeto.excluir(tabela, &ids);
        Ok(())
    })
}

#[tauri::command]
fn mover_registro(app: State<App>, tabela: Tabela, id: i64, delta: i64) -> Res<Estado> {
    alterar(&app, |d| {
        d.projeto.mover(tabela, id, delta);
        Ok(())
    })
}

#[tauri::command]
fn duplicar_registro(app: State<App>, tabela: Tabela, id: i64) -> Res<Estado> {
    alterar(&app, |d| d.projeto.duplicar(tabela, id).map(|_| ()).map_err(|e| e.to_string()))
}

#[tauri::command]
fn salvar_config(app: State<App>, config: Config) -> Res<Estado> {
    alterar(&app, |d| {
        d.projeto.config = config;
        Ok(())
    })
}

/// Congela o planejamento atual como linha de base (para o planejado x realizado).
#[tauri::command]
fn salvar_linha_base(app: State<App>) -> Res<Estado> {
    alterar(&app, |d| {
        let hoje = chrono::Local::now().date_naive();
        let r = custos_core::calcular(&d.projeto, hoje);
        d.projeto.salvar_linha_base(&r, hoje);
        Ok(())
    })
}

#[tauri::command]
fn limpar_linha_base(app: State<App>) -> Res<Estado> {
    alterar(&app, |d| {
        d.projeto.limpar_linha_base();
        Ok(())
    })
}

/// Arrastar/esticar a barra no Gantt (datas "AAAA-MM-DD").
#[tauri::command]
fn ajustar_tarefa(app: State<App>, codigo: String, inicio: Option<NaiveDate>, fim: Option<NaiveDate>,
                  inicio_atual: Option<NaiveDate>) -> Res<Estado> {
    alterar(&app, |d| {
        if d.projeto.ajustar_tarefa(&codigo, inicio, fim, inicio_atual) {
            Ok(())
        } else {
            Err("Só sub-etapas (ou etapas sem sub-etapas) podem ser arrastadas".into())
        }
    })
}

/// Nivela os recursos (atrasa tarefas até a mão de obra caber na capacidade das pessoas cadastradas).
#[tauri::command]
fn nivelar_recursos(app: State<App>) -> Res<Estado> {
    alterar(&app, |d| {
        let r = custos_core::nivelamento::nivelar(&mut d.projeto, chrono::Local::now().date_naive());
        if r.atrasadas.is_empty() {
            Err(if r.nao_cabem.is_empty() {
                "Nada a nivelar: nenhuma função passa da capacidade (ou não há pessoas cadastradas).".into()
            } else {
                format!("Nenhuma tarefa precisou ser atrasada. Estas não cabem nem sozinhas na capacidade \
                         (aumente a duração ou cadastre mais pessoas): {}", r.nao_cabem.join(", "))
            })
        } else {
            Ok(())
        }
    })
}

/// Zera os atrasos de nivelamento.
#[tauri::command]
fn limpar_nivelamento(app: State<App>) -> Res<Estado> {
    alterar(&app, |d| {
        custos_core::nivelamento::limpar(&mut d.projeto);
        Ok(())
    })
}

/// Vincula as linhas selecionadas em sequência (término-início).
#[tauri::command]
fn vincular(app: State<App>, codigos: Vec<String>) -> Res<Estado> {
    alterar(&app, |d| {
        d.projeto.vincular_em_sequencia(&codigos);
        Ok(())
    })
}

/// Remove os vínculos entre as linhas selecionadas.
#[tauri::command]
fn desvincular(app: State<App>, codigos: Vec<String>) -> Res<Estado> {
    alterar(&app, |d| {
        d.projeto.desvincular(&codigos);
        Ok(())
    })
}

/// Exporta o cronograma para XML do MS Project.
#[tauri::command]
fn exportar_xml(app: State<App>, caminho: String) -> Res<()> {
    let g = app.doc.lock().map_err(|_| "estado bloqueado".to_string())?;
    g.as_ref().ok_or("Nenhum projeto aberto")?.exportar_xml(&caminho)
}

/// Importa um XML do MS Project como projeto novo.
#[tauri::command]
fn importar_xml(app: State<App>, caminho_xml: String, caminho_novo: String) -> Res<Estado> {
    let doc = Documento::importar_xml(&caminho_xml, &caminho_novo)?;
    let estado = doc.estado();
    documento::lembrar_recente(&estado.caminho);
    *app.doc.lock().unwrap() = Some(doc);
    Ok(estado)
}

#[tauri::command]
fn desfazer(app: State<App>) -> Res<Estado> {
    let mut g = app.doc.lock().unwrap();
    let doc = g.as_mut().ok_or("Nenhum projeto aberto")?;
    doc.desfazer()?;
    Ok(doc.estado())
}

#[tauri::command]
fn refazer(app: State<App>) -> Res<Estado> {
    let mut g = app.doc.lock().unwrap();
    let doc = g.as_mut().ok_or("Nenhum projeto aberto")?;
    doc.refazer()?;
    Ok(doc.estado())
}

#[tauri::command]
fn recentes() -> Vec<String> {
    documento::ler_recentes()
}

#[tauri::command]
fn arquivo_inicial(app: State<App>) -> Option<String> {
    app.arquivo_inicial.lock().unwrap().take()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // primeiro argumento que termine em .engcusto (abertura por duplo clique)
    let inicial = std::env::args().skip(1).find(|a| a.to_lowercase().ends_with(".engcusto"));
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(App { doc: Mutex::new(None), arquivo_inicial: Mutex::new(inicial) })
        .setup(|app| {
            if let Ok(dir) = app.path().app_config_dir() {
                documento::definir_pasta_config(dir);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            novo_projeto, abrir_projeto, salvar_como, fechar_projeto, estado_atual, recalcular,
            salvar_registro, excluir_registros, mover_registro, duplicar_registro, salvar_config,
            salvar_linha_base, limpar_linha_base, ajustar_tarefa, vincular, desvincular, nivelar_recursos, limpar_nivelamento,
            exportar_xml, importar_xml, desfazer, refazer, recentes, arquivo_inicial
        ])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o Eng Custos");
}
