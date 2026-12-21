//! Documento aberto: caminho do arquivo, projeto em memória e histórico de desfazer/refazer.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use chrono::Local;
use custos_core::{arquivo, calcular, modelos, Projeto, Resultado};
use serde::Serialize;

/// Quantas alterações ficam guardadas para desfazer.
const LIMITE_HISTORICO: usize = 100;

pub struct Documento {
    pub caminho: PathBuf,
    pub projeto: Projeto,
    desfazer: Vec<Projeto>,
    refazer: Vec<Projeto>,
}

/// O que a interface recebe depois de cada operação.
#[derive(Serialize)]
pub struct Estado {
    pub caminho: String,
    pub projeto: Projeto,
    pub resultado: Resultado,
    pub pode_desfazer: bool,
    pub pode_refazer: bool,
}

impl Documento {
    pub fn novo(caminho: &str, modelo: &str) -> Result<Self, String> {
        let projeto = match modelo {
            "exemplo" => modelos::exemplo_elevador(),
            _ => {
                let mut p = modelos::em_branco();
                // nome do projeto = nome do arquivo
                if let Some(n) = Path::new(caminho).file_stem() {
                    p.config.nome = n.to_string_lossy().to_string();
                }
                p
            }
        };
        let caminho = com_extensao(caminho);
        if caminho.exists() {
            std::fs::remove_file(&caminho).map_err(|e| format!("não foi possível substituir o arquivo: {e}"))?;
        }
        let doc = Self { caminho, projeto, desfazer: Vec::new(), refazer: Vec::new() };
        doc.gravar()?;
        Ok(doc)
    }

    /// Cria um projeto novo a partir de um XML do MS Project.
    pub fn importar_xml(caminho_xml: &str, caminho_novo: &str) -> Result<Self, String> {
        let xml = std::fs::read_to_string(caminho_xml).map_err(|e| format!("não foi possível ler o XML: {e}"))?;
        let projeto = custos_core::mspdi::importar(&xml, modelos::em_branco()).map_err(|e| e.to_string())?;
        let caminho = com_extensao(caminho_novo);
        if caminho.exists() {
            std::fs::remove_file(&caminho).map_err(|e| format!("não foi possível substituir o arquivo: {e}"))?;
        }
        let doc = Self { caminho, projeto, desfazer: Vec::new(), refazer: Vec::new() };
        doc.gravar()?;
        Ok(doc)
    }

    /// Grava o cronograma como XML do MS Project.
    pub fn exportar_xml(&self, caminho: &str) -> Result<(), String> {
        let r = calcular(&self.projeto, Local::now().date_naive());
        let xml = custos_core::mspdi::exportar(&self.projeto, &r);
        let mut c = PathBuf::from(caminho);
        if c.extension().is_none() {
            c.set_extension("xml");
        }
        std::fs::write(&c, xml).map_err(|e| format!("não foi possível gravar o XML: {e}"))
    }

    pub fn abrir(caminho: &str) -> Result<Self, String> {
        let caminho = PathBuf::from(caminho);
        let projeto = arquivo::abrir(&caminho).map_err(|e| e.to_string())?;
        Ok(Self { caminho, projeto, desfazer: Vec::new(), refazer: Vec::new() })
    }

    pub fn gravar(&self) -> Result<(), String> {
        arquivo::gravar(&self.caminho, &self.projeto).map_err(|e| format!("não foi possível salvar: {e}"))
    }

    pub fn salvar_como(&mut self, caminho: &str) -> Result<(), String> {
        let novo = com_extensao(caminho);
        if novo.exists() && novo != self.caminho {
            std::fs::remove_file(&novo).map_err(|e| format!("não foi possível substituir o arquivo: {e}"))?;
        }
        self.caminho = novo;
        self.gravar()
    }

    /// Guarda uma cópia antes de alterar (para desfazer).
    pub fn lembrar(&mut self) {
        self.desfazer.push(self.projeto.clone());
        if self.desfazer.len() > LIMITE_HISTORICO {
            self.desfazer.remove(0);
        }
        self.refazer.clear();
    }

    /// Desfaz o `lembrar` de uma alteração que falhou.
    pub fn descartar_lembranca(&mut self) {
        if let Some(p) = self.desfazer.pop() {
            self.projeto = p;
        }
    }

    pub fn desfazer(&mut self) -> Result<(), String> {
        let anterior = self.desfazer.pop().ok_or("Nada para desfazer")?;
        self.refazer.push(std::mem::replace(&mut self.projeto, anterior));
        self.gravar()
    }

    pub fn refazer(&mut self) -> Result<(), String> {
        let proximo = self.refazer.pop().ok_or("Nada para refazer")?;
        self.desfazer.push(std::mem::replace(&mut self.projeto, proximo));
        self.gravar()
    }

    pub fn estado(&self) -> Estado {
        Estado {
            caminho: self.caminho.to_string_lossy().to_string(),
            resultado: calcular(&self.projeto, Local::now().date_naive()),
            projeto: self.projeto.clone(),
            pode_desfazer: !self.desfazer.is_empty(),
            pode_refazer: !self.refazer.is_empty(),
        }
    }
}

fn com_extensao(caminho: &str) -> PathBuf {
    let p = PathBuf::from(caminho);
    if p.extension().map(|e| e.eq_ignore_ascii_case("engcusto")).unwrap_or(false) {
        p
    } else {
        p.with_extension("engcusto")
    }
}

// ---------------------------------------------------------------------------------------------
// Arquivos recentes (guardados em <config do app>/recentes.json)
// ---------------------------------------------------------------------------------------------

static PASTA_CONFIG: OnceLock<PathBuf> = OnceLock::new();

pub fn definir_pasta_config(p: PathBuf) {
    let _ = std::fs::create_dir_all(&p);
    let _ = PASTA_CONFIG.set(p);
}

fn arquivo_recentes() -> Option<PathBuf> {
    PASTA_CONFIG.get().map(|p| p.join("recentes.json"))
}

pub fn ler_recentes() -> Vec<String> {
    let Some(a) = arquivo_recentes() else { return Vec::new() };
    let lista: Vec<String> = std::fs::read_to_string(a).ok()
        .and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    lista.into_iter().filter(|c| Path::new(c).exists()).collect()
}

pub fn lembrar_recente(caminho: &str) {
    let Some(a) = arquivo_recentes() else { return };
    let caminho = com_extensao(caminho).to_string_lossy().to_string();
    let mut lista = ler_recentes();
    lista.retain(|c| c != &caminho);
    lista.insert(0, caminho);
    lista.truncate(10);
    let _ = std::fs::write(a, serde_json::to_string_pretty(&lista).unwrap_or_default());
}
