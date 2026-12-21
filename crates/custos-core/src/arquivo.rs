//! Arquivo de projeto `.engcusto`: um banco SQLite com uma tabela por lista do projeto.
//!
//! As tabelas são geradas a partir das próprias estruturas (via `serde`), então acrescentar um
//! campo numa struct do [`crate::modelo`] cria a coluna automaticamente ao abrir/gravar arquivos
//! antigos (`ALTER TABLE ... ADD COLUMN`). Os dados ficam legíveis por qualquer ferramenta de SQLite.
//!
//! A gravação é feita inteira dentro de uma transação: ou grava tudo, ou nada muda.

use std::path::Path;

use rusqlite::{params_from_iter, types::Value as SqlValue, Connection, Transaction};
use serde::{de::DeserializeOwned, Serialize};
use serde_json::{Map, Value};

use crate::modelo::*;

/// Versão do formato do arquivo (gravada na tabela `meta`).
pub const VERSAO_FORMATO: i64 = 1;

#[derive(Debug, thiserror::Error)]
pub enum ErroArquivo {
    #[error("erro no banco de dados: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("erro ao converter dados: {0}")]
    Json(#[from] serde_json::Error),
    #[error("o arquivo não é um projeto do Eng Custos")]
    NaoEhProjeto,
    #[error("o arquivo foi criado por uma versão mais nova do Eng Custos (formato {0})")]
    VersaoNova(i64),
}

/// Grava o projeto inteiro no arquivo (cria o arquivo se não existir).
pub fn gravar(caminho: &Path, p: &Projeto) -> Result<(), ErroArquivo> {
    let mut con = Connection::open(caminho)?;
    con.pragma_update(None, "journal_mode", "DELETE")?;
    let tx = con.transaction()?;
    tx.execute_batch("CREATE TABLE IF NOT EXISTS meta (chave TEXT PRIMARY KEY, valor TEXT)")?;
    tx.execute("INSERT OR REPLACE INTO meta VALUES ('aplicativo', 'Eng Custos')", [])?;
    tx.execute("INSERT OR REPLACE INTO meta VALUES ('versao_formato', ?1)", [VERSAO_FORMATO.to_string()])?;
    gravar_tabela(&tx, "config", std::slice::from_ref(&p.config))?;
    gravar_tabela(&tx, "parametros", &p.parametros)?;
    gravar_tabela(&tx, "feriados", &p.feriados)?;
    gravar_tabela(&tx, "eap", &p.eap)?;
    gravar_tabela(&tx, "servicos", &p.servicos)?;
    gravar_tabela(&tx, "composicoes", &p.composicoes)?;
    gravar_tabela(&tx, "materiais", &p.materiais)?;
    gravar_tabela(&tx, "consumiveis", &p.consumiveis)?;
    gravar_tabela(&tx, "mao_obra", &p.mao_obra)?;
    gravar_tabela(&tx, "equipamentos", &p.equipamentos)?;
    gravar_tabela(&tx, "terceiros", &p.terceiros)?;
    gravar_tabela(&tx, "ferramentas", &p.ferramentas)?;
    gravar_tabela(&tx, "qualificacoes", &p.qualificacoes)?;
    gravar_tabela(&tx, "epis", &p.epis)?;
    gravar_tabela(&tx, "pessoas", &p.pessoas)?;
    gravar_tabela(&tx, "pessoa_qualificacoes", &p.pessoa_qualificacoes)?;
    gravar_tabela(&tx, "requisitos", &p.requisitos)?;
    gravar_tabela(&tx, "pre_requisitos", &p.pre_requisitos)?;
    gravar_tabela(&tx, "apontamentos", &p.apontamentos)?;
    gravar_tabela(&tx, "linha_base", &p.linha_base)?;
    tx.commit()?;
    Ok(())
}

/// Lê um projeto do arquivo.
pub fn abrir(caminho: &Path) -> Result<Projeto, ErroArquivo> {
    let con = Connection::open(caminho)?;
    let app: Option<String> = con
        .query_row("SELECT valor FROM meta WHERE chave = 'aplicativo'", [], |r| r.get(0))
        .ok();
    if app.as_deref() != Some("Eng Custos") {
        return Err(ErroArquivo::NaoEhProjeto);
    }
    let versao: i64 = con
        .query_row("SELECT valor FROM meta WHERE chave = 'versao_formato'", [], |r| r.get::<_, String>(0))
        .ok().and_then(|v| v.parse().ok()).unwrap_or(1);
    if versao > VERSAO_FORMATO {
        return Err(ErroArquivo::VersaoNova(versao));
    }
    let mut p = Projeto {
        config: ler_tabela::<Config>(&con, "config")?.into_iter().next().unwrap_or_default(),
        parametros: ler_tabela(&con, "parametros")?,
        feriados: ler_tabela(&con, "feriados")?,
        eap: ler_tabela(&con, "eap")?,
        servicos: ler_tabela(&con, "servicos")?,
        composicoes: ler_tabela(&con, "composicoes")?,
        materiais: ler_tabela(&con, "materiais")?,
        consumiveis: ler_tabela(&con, "consumiveis")?,
        mao_obra: ler_tabela(&con, "mao_obra")?,
        equipamentos: ler_tabela(&con, "equipamentos")?,
        terceiros: ler_tabela(&con, "terceiros")?,
        ferramentas: ler_tabela(&con, "ferramentas")?,
        qualificacoes: ler_tabela(&con, "qualificacoes")?,
        epis: ler_tabela(&con, "epis")?,
        pessoas: ler_tabela(&con, "pessoas")?,
        pessoa_qualificacoes: ler_tabela(&con, "pessoa_qualificacoes")?,
        requisitos: ler_tabela(&con, "requisitos")?,
        pre_requisitos: ler_tabela(&con, "pre_requisitos")?,
        apontamentos: ler_tabela(&con, "apontamentos")?,
        linha_base: ler_tabela(&con, "linha_base")?,
    };
    p.normalizar(); // converte formatos antigos (predecessoras da 1.0/1.1 etc.)
    Ok(p)
}

// ---------------------------------------------------------------------------------------------
// Tabelas genéricas a partir das structs
// ---------------------------------------------------------------------------------------------

/// Campos de uma struct, com o tipo SQLite correspondente, obtidos de uma instância modelo.
fn campos(modelo: &Value) -> Vec<(String, &'static str)> {
    let Value::Object(m) = modelo else { return Vec::new() };
    m.iter().map(|(k, v)| {
        let tipo = match v {
            Value::Bool(_) => "INTEGER",
            Value::Number(n) if n.is_f64() => "REAL",
            Value::Number(_) => "INTEGER",
            _ => "TEXT",
        };
        (k.clone(), tipo)
    }).collect()
}

/// Instância "modelo" de cada tabela (define colunas e tipos).
fn modelo_de(tabela: &str) -> Value {
    let v = match tabela {
        "config" => serde_json::to_value(Config::default()),
        "parametros" => serde_json::to_value(Parametro::default()),
        "feriados" => serde_json::to_value(Feriado { id: 0, data: Config::default().data_inicio, descricao: String::new(), trabalha: false }),
        "eap" => serde_json::to_value(ItemEap::default()),
        "servicos" => serde_json::to_value(Servico::default()),
        "composicoes" => serde_json::to_value(Composicao::default()),
        "materiais" => serde_json::to_value(Material::default()),
        "consumiveis" => serde_json::to_value(Consumivel::default()),
        "mao_obra" => serde_json::to_value(MaoObra::default()),
        "equipamentos" => serde_json::to_value(Equipamento::default()),
        "terceiros" => serde_json::to_value(Terceiro::default()),
        "ferramentas" => serde_json::to_value(Ferramenta::default()),
        "qualificacoes" => serde_json::to_value(Qualificacao::default()),
        "epis" => serde_json::to_value(Epi::default()),
        "pessoas" => serde_json::to_value(Pessoa::default()),
        "pessoa_qualificacoes" => serde_json::to_value(PessoaQualificacao::default()),
        "requisitos" => serde_json::to_value(Requisito::default()),
        "pre_requisitos" => serde_json::to_value(PreRequisito::default()),
        "apontamentos" => serde_json::to_value(Apontamento::default()),
        "linha_base" => serde_json::to_value(LinhaBase::default()),
        _ => Ok(Value::Null),
    };
    // serde_json mantém f64 como "float" mesmo quando o valor é inteiro (0.0),
    // então `is_f64()` distingue corretamente campos REAL de INTEGER.
    v.unwrap_or(Value::Null)
}

/// Cria a tabela e acrescenta colunas que faltarem (arquivos de versões antigas).
fn garantir_tabela(tx: &Transaction, nome: &str, cols: &[(String, &str)]) -> Result<(), ErroArquivo> {
    let defs: Vec<String> = cols.iter().map(|(c, t)| format!("\"{c}\" {t}")).collect();
    tx.execute_batch(&format!("CREATE TABLE IF NOT EXISTS \"{nome}\" ({})", defs.join(", ")))?;
    let existentes: Vec<String> = {
        let mut st = tx.prepare(&format!("PRAGMA table_info(\"{nome}\")"))?;
        let v = st.query_map([], |r| r.get::<_, String>(1))?.collect::<Result<_, _>>()?;
        v
    };
    for (c, t) in cols {
        if !existentes.iter().any(|e| e == c) {
            tx.execute_batch(&format!("ALTER TABLE \"{nome}\" ADD COLUMN \"{c}\" {t}"))?;
        }
    }
    Ok(())
}

fn gravar_tabela<T: Serialize>(tx: &Transaction, nome: &str, itens: &[T]) -> Result<(), ErroArquivo> {
    let cols = campos(&modelo_de(nome));
    garantir_tabela(tx, nome, &cols)?;
    tx.execute(&format!("DELETE FROM \"{nome}\""), [])?;
    let lista: Vec<String> = cols.iter().map(|(c, _)| format!("\"{c}\"")).collect();
    let marcas: Vec<String> = (1..=cols.len()).map(|i| format!("?{i}")).collect();
    let mut st = tx.prepare(&format!("INSERT INTO \"{nome}\" ({}) VALUES ({})", lista.join(","), marcas.join(",")))?;
    for item in itens {
        let Value::Object(m) = serde_json::to_value(item)? else { continue };
        let valores: Vec<SqlValue> = cols.iter().map(|(c, _)| json_para_sql(m.get(c))).collect();
        st.execute(params_from_iter(valores))?;
    }
    Ok(())
}

fn ler_tabela<T: DeserializeOwned>(con: &Connection, nome: &str) -> Result<Vec<T>, ErroArquivo> {
    let existe: bool = con.query_row(
        "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = ?1", [nome], |r| r.get::<_, i64>(0),
    )? > 0;
    if !existe {
        return Ok(Vec::new());
    }
    let modelo = modelo_de(nome);
    let Value::Object(padrao) = &modelo else { return Ok(Vec::new()) };
    let mut st = con.prepare(&format!("SELECT * FROM \"{nome}\" ORDER BY rowid"))?;
    let nomes: Vec<String> = st.column_names().iter().map(|s| s.to_string()).collect();
    let mut linhas = st.query([])?;
    let mut saida = Vec::new();
    while let Some(l) = linhas.next()? {
        // começa com os valores padrão (colunas que faltarem ficam com o padrão)
        let mut obj: Map<String, Value> = padrao.clone();
        for (i, n) in nomes.iter().enumerate() {
            let Some(tipo_padrao) = padrao.get(n) else { continue };
            let v: SqlValue = l.get(i)?;
            obj.insert(n.clone(), sql_para_json(v, tipo_padrao));
        }
        saida.push(serde_json::from_value(Value::Object(obj))?);
    }
    Ok(saida)
}

fn json_para_sql(v: Option<&Value>) -> SqlValue {
    match v {
        None | Some(Value::Null) => SqlValue::Null,
        Some(Value::Bool(b)) => SqlValue::Integer(*b as i64),
        Some(Value::Number(n)) => {
            if let Some(i) = n.as_i64() { SqlValue::Integer(i) } else { SqlValue::Real(n.as_f64().unwrap_or(0.0)) }
        }
        Some(Value::String(s)) => SqlValue::Text(s.clone()),
        Some(outro) => SqlValue::Text(outro.to_string()),
    }
}

/// Converte o valor lido do SQLite para o tipo esperado pela struct (bool, número ou texto).
fn sql_para_json(v: SqlValue, padrao: &Value) -> Value {
    match (v, padrao) {
        (SqlValue::Null, p) => p.clone(),
        (SqlValue::Integer(i), Value::Bool(_)) => Value::Bool(i != 0),
        (SqlValue::Integer(i), Value::Number(n)) if n.is_f64() => Value::from(i as f64),
        (SqlValue::Integer(i), Value::String(_)) => Value::String(i.to_string()),
        (SqlValue::Integer(i), _) => Value::from(i),
        (SqlValue::Real(f), Value::Number(n)) if !n.is_f64() => Value::from(f.round() as i64),
        (SqlValue::Real(f), Value::String(_)) => Value::String(f.to_string()),
        (SqlValue::Real(f), _) => Value::from(f),
        (SqlValue::Text(s), Value::Number(n)) => {
            let f = s.replace(',', ".").parse::<f64>().unwrap_or(0.0);
            if n.is_f64() { Value::from(f) } else { Value::from(f as i64) }
        }
        (SqlValue::Text(s), Value::Bool(_)) => Value::Bool(matches!(s.as_str(), "1" | "true" | "Sim" | "sim")),
        (SqlValue::Text(s), _) => Value::String(s),
        (SqlValue::Blob(_), p) => p.clone(),
    }
}
