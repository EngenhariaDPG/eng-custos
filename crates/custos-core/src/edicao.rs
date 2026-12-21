//! Edição do projeto: incluir, alterar, excluir e mover registros de qualquer lista,
//! com atualização das referências quando um código é renomeado.
//!
//! A interface envia o registro como JSON; aqui ele é validado contra a struct da tabela.

use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::Value;

use crate::modelo::*;

/// Listas editáveis do projeto.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Tabela {
    Parametros,
    Feriados,
    Eap,
    Servicos,
    Composicoes,
    Materiais,
    Consumiveis,
    MaoObra,
    Equipamentos,
    Terceiros,
    Ferramentas,
    Qualificacoes,
    Epis,
    Pessoas,
    PessoaQualificacoes,
    Requisitos,
    PreRequisitos,
    Apontamentos,
}

#[derive(Debug, thiserror::Error)]
pub enum ErroEdicao {
    #[error("dados inválidos: {0}")]
    Json(#[from] serde_json::Error),
    #[error("registro {0} não encontrado")]
    NaoEncontrado(i64),
    #[error("o código {0} já existe nesta lista")]
    CodigoRepetido(String),
}

/// Operações comuns a todos os registros.
pub trait Registro: Serialize + DeserializeOwned + Clone {
    fn id(&self) -> i64;
    fn set_id(&mut self, id: i64);
    fn set_ordem(&mut self, _o: i64) {}
    /// Código que identifica o registro em outras listas (se houver).
    fn codigo(&self) -> Option<&str> {
        None
    }
}

macro_rules! registro {
    ($t:ty, codigo) => {
        impl Registro for $t {
            fn id(&self) -> i64 { self.id }
            fn set_id(&mut self, id: i64) { self.id = id }
            fn set_ordem(&mut self, o: i64) { self.ordem = o }
            fn codigo(&self) -> Option<&str> { Some(self.codigo.as_str()) }
        }
    };
    ($t:ty, $campo:ident) => {
        impl Registro for $t {
            fn id(&self) -> i64 { self.id }
            fn set_id(&mut self, id: i64) { self.id = id }
            fn set_ordem(&mut self, o: i64) { self.ordem = o }
            fn codigo(&self) -> Option<&str> { Some(self.$campo.as_str()) }
        }
    };
}
registro!(ItemEap, codigo);
registro!(Servico, codigo);
registro!(Material, codigo);
registro!(Consumivel, codigo);
registro!(MaoObra, codigo);
registro!(Equipamento, codigo);
registro!(Terceiro, codigo);
registro!(Parametro, nome);
registro!(Ferramenta, codigo);
registro!(Qualificacao, codigo);
registro!(Epi, codigo);
registro!(Pessoa, codigo);

/// Registros sem código próprio (ligações e lançamentos).
macro_rules! registro_sem_codigo {
    ($($t:ty),*) => {$(
        impl Registro for $t {
            fn id(&self) -> i64 { self.id }
            fn set_id(&mut self, id: i64) { self.id = id }
            fn set_ordem(&mut self, o: i64) { self.ordem = o }
        }
    )*};
}
registro_sem_codigo!(PessoaQualificacao, Requisito, PreRequisito, Apontamento);

impl Registro for Composicao {
    fn id(&self) -> i64 { self.id }
    fn set_id(&mut self, id: i64) { self.id = id }
    fn set_ordem(&mut self, o: i64) { self.ordem = o }
}

impl Registro for Feriado {
    fn id(&self) -> i64 { self.id }
    fn set_id(&mut self, id: i64) { self.id = id }
}

/// Aplica uma função genérica sobre a lista escolhida.
macro_rules! na_lista {
    ($p:expr, $t:expr, |$v:ident| $corpo:expr) => {
        match $t {
            Tabela::Parametros => { let $v = &mut $p.parametros; $corpo }
            Tabela::Feriados => { let $v = &mut $p.feriados; $corpo }
            Tabela::Eap => { let $v = &mut $p.eap; $corpo }
            Tabela::Servicos => { let $v = &mut $p.servicos; $corpo }
            Tabela::Composicoes => { let $v = &mut $p.composicoes; $corpo }
            Tabela::Materiais => { let $v = &mut $p.materiais; $corpo }
            Tabela::Consumiveis => { let $v = &mut $p.consumiveis; $corpo }
            Tabela::MaoObra => { let $v = &mut $p.mao_obra; $corpo }
            Tabela::Equipamentos => { let $v = &mut $p.equipamentos; $corpo }
            Tabela::Terceiros => { let $v = &mut $p.terceiros; $corpo }
            Tabela::Ferramentas => { let $v = &mut $p.ferramentas; $corpo }
            Tabela::Qualificacoes => { let $v = &mut $p.qualificacoes; $corpo }
            Tabela::Epis => { let $v = &mut $p.epis; $corpo }
            Tabela::Pessoas => { let $v = &mut $p.pessoas; $corpo }
            Tabela::PessoaQualificacoes => { let $v = &mut $p.pessoa_qualificacoes; $corpo }
            Tabela::Requisitos => { let $v = &mut $p.requisitos; $corpo }
            Tabela::PreRequisitos => { let $v = &mut $p.pre_requisitos; $corpo }
            Tabela::Apontamentos => { let $v = &mut $p.apontamentos; $corpo }
        }
    };
}

impl Projeto {
    /// Inclui (id = 0 ou inexistente) ou altera um registro. Retorna o id gravado.
    /// `apos` (opcional) posiciona um registro novo logo depois do registro com esse id.
    pub fn salvar_registro(&mut self, tabela: Tabela, json: Value, apos: Option<i64>) -> Result<i64, ErroEdicao> {
        let mut renomeio: Option<(String, String)> = None;
        let id = na_lista!(self, tabela, |lista| salvar_em(lista, json, apos, &mut renomeio))?;
        if let Some((antigo, novo)) = renomeio {
            self.renomear_codigo(tabela, &antigo, &novo);
        }
        Ok(id)
    }

    /// Exclui registros pelo id.
    pub fn excluir(&mut self, tabela: Tabela, ids: &[i64]) {
        na_lista!(self, tabela, |lista| {
            lista.retain(|r| !ids.contains(&r.id()));
            renumerar(lista);
        })
    }

    /// Move um registro para cima (delta < 0) ou para baixo (delta > 0).
    pub fn mover(&mut self, tabela: Tabela, id: i64, delta: i64) {
        na_lista!(self, tabela, |lista| {
            if let Some(i) = lista.iter().position(|r| r.id() == id) {
                let j = (i as i64 + delta).clamp(0, lista.len() as i64 - 1) as usize;
                let item = lista.remove(i);
                lista.insert(j, item);
                renumerar(lista);
            }
        })
    }

    /// Duplica um registro (o novo vem logo abaixo, com código sugerido "…-cópia").
    pub fn duplicar(&mut self, tabela: Tabela, id: i64) -> Result<i64, ErroEdicao> {
        let json = na_lista!(self, tabela, |lista| {
            let r = lista.iter().find(|r| r.id() == id).ok_or(ErroEdicao::NaoEncontrado(id))?;
            serde_json::to_value(r)?
        });
        let mut json = json;
        if let Value::Object(m) = &mut json {
            m.insert("id".into(), Value::from(0));
            for campo in ["codigo", "nome"] {
                if let Some(Value::String(s)) = m.get(campo).cloned() {
                    if !s.is_empty() && tabela != Tabela::Composicoes {
                        m.insert(campo.into(), Value::String(format!("{s}-cópia")));
                    }
                }
            }
        }
        self.salvar_registro(tabela, json, Some(id))
    }

    /// Atualiza todas as referências a um código renomeado.
    pub fn renomear_codigo(&mut self, tabela: Tabela, antigo: &str, novo: &str) {
        if antigo.is_empty() || antigo == novo {
            return;
        }
        match tabela {
            Tabela::Eap => {
                // etapa renomeada: as sub-etapas mudam de prefixo (E05.01 -> E07.01)
                let mut trocas = vec![(antigo.to_string(), novo.to_string())];
                if !eh_sub(antigo) && !eh_sub(novo) {
                    for it in self.eap.iter_mut() {
                        if let Some(resto) = it.codigo.strip_prefix(&format!("{antigo}.")) {
                            let n = format!("{novo}.{resto}");
                            trocas.push((it.codigo.clone(), n.clone()));
                            it.codigo = n;
                        }
                    }
                }
                for (a, n) in &trocas {
                    for it in self.eap.iter_mut() {
                        it.predecessoras = crate::cronograma::renomear_em_vinculos(&it.predecessoras, a, n);
                        for p in [&mut it.pred1, &mut it.pred2, &mut it.pred3] {
                            if p.trim() == a { *p = n.clone(); }
                        }
                    }
                    for s in self.servicos.iter_mut() {
                        if s.sub.trim() == a { s.sub = n.clone(); }
                    }
                    for b in self.linha_base.iter_mut() {
                        if b.nivel == "EAP" && b.codigo == *a { b.codigo = n.clone(); }
                    }
                }
            }
            Tabela::Servicos => {
                let troca = |s: &mut String| if s.trim() == antigo { *s = novo.to_string() };
                for c in self.composicoes.iter_mut() { troca(&mut c.servico); }
                for c in self.requisitos.iter_mut() { troca(&mut c.servico); }
                for c in self.pre_requisitos.iter_mut() { troca(&mut c.servico); }
                for c in self.apontamentos.iter_mut() { troca(&mut c.servico); }
                for b in self.linha_base.iter_mut().filter(|b| b.nivel == "Serviço") { troca(&mut b.codigo); }
            }
            Tabela::Ferramentas | Tabela::Qualificacoes | Tabela::Epis => {
                let tipo = match tabela {
                    Tabela::Ferramentas => TipoRequisito::Ferramenta,
                    Tabela::Qualificacoes => TipoRequisito::Qualificacao,
                    _ => TipoRequisito::Epi,
                };
                for r in self.requisitos.iter_mut() {
                    if r.tipo == tipo && r.codigo.trim() == antigo { r.codigo = novo.to_string(); }
                }
                if tabela == Tabela::Qualificacoes {
                    for q in self.pessoa_qualificacoes.iter_mut() {
                        if q.qualificacao.trim() == antigo { q.qualificacao = novo.to_string(); }
                    }
                }
            }
            Tabela::Pessoas => {
                let troca = |s: &mut String| if s.trim() == antigo { *s = novo.to_string() };
                for q in self.pessoa_qualificacoes.iter_mut() { troca(&mut q.pessoa); }
                for s in self.servicos.iter_mut() { troca(&mut s.responsavel); }
                for s in self.pre_requisitos.iter_mut() { troca(&mut s.responsavel); }
                for a in self.apontamentos.iter_mut().filter(|a| a.tipo == Tipo::MaoObra) { troca(&mut a.recurso); }
            }
            Tabela::Parametros => {
                let troca = |s: &mut String| *s = trocar_palavra(s, antigo, novo);
                for x in self.parametros.iter_mut() { troca(&mut x.valor); }
                for x in self.servicos.iter_mut() { troca(&mut x.qtd); }
                for x in self.composicoes.iter_mut() { troca(&mut x.coef); }
            }
            _ => {
                let tipo = match tabela {
                    Tabela::Materiais => Tipo::Material,
                    Tabela::Consumiveis => Tipo::Consumivel,
                    Tabela::MaoObra => Tipo::MaoObra,
                    Tabela::Equipamentos => Tipo::Equipamento,
                    Tabela::Terceiros => Tipo::Terceiro,
                    _ => return, // tabelas sem código referenciado (ligações e lançamentos)
                };
                for c in self.composicoes.iter_mut() {
                    if c.tipo == tipo && c.insumo.trim() == antigo { c.insumo = novo.to_string(); }
                }
                // apontamentos: pessoa (MO) usa o código da pessoa; os demais tipos usam o código do insumo
                if tipo != Tipo::MaoObra {
                    for a in self.apontamentos.iter_mut() {
                        if a.tipo == tipo && a.recurso.trim() == antigo { a.recurso = novo.to_string(); }
                    }
                } else {
                    for pe in self.pessoas.iter_mut() {
                        if pe.funcao.trim() == antigo { pe.funcao = novo.to_string(); }
                    }
                }
            }
        }
    }

    /// Ajusta dados de versões antigas do arquivo (chamado ao abrir).
    pub fn normalizar(&mut self) {
        crate::cronograma::migrar_formato_antigo(&mut self.eap);
        if self.config.dias_semana.chars().count() != 7 {
            self.config.dias_semana = "1111100".into();
        }
    }

    /// Ajuste feito arrastando a barra no Gantt.
    /// - `inicio`: novo início → restrição "Não iniciar antes de" nessa data (como no MS Project).
    /// - `fim`: novo término → duração = dias úteis entre o início atual e o novo término.
    /// Só vale para linhas folha (sub-etapas ou etapas sem sub-etapas). Retorna false se nada mudou.
    pub fn ajustar_tarefa(&mut self, codigo: &str, inicio: Option<chrono::NaiveDate>,
                          fim: Option<chrono::NaiveDate>, inicio_atual: Option<chrono::NaiveDate>) -> bool {
        let codigo = codigo.trim();
        let tem_sub = self.eap.iter().any(|e| eh_sub(&e.codigo) && etapa_de(&e.codigo) == codigo);
        if tem_sub {
            return false;
        }
        let cal = crate::calc::calendario_do_projeto(self);
        let Some(it) = self.eap.iter_mut().find(|e| e.codigo.trim() == codigo) else { return false };
        let mut mudou = false;
        if let Some(d) = inicio {
            let d = cal.proximo_util(d);
            if it.manual {
                // tarefa manual: a data arrastada vira o início manual
                it.inicio_manual = Some(d);
            } else {
                it.restricao = "Não iniciar antes de".into();
                it.restricao_data = Some(d);
            }
            mudou = true;
        }
        if let Some(f) = fim {
            let ini = inicio.or(inicio_atual);
            if let Some(ini) = ini {
                let ini = cal.proximo_util(ini);
                it.duracao = if f < ini { 0 } else { cal.dias_uteis(ini, f).max(1) };
                mudou = true;
            }
        }
        mudou
    }

    /// Vincula as linhas em sequência (cada uma depende da anterior, término-início),
    /// como o botão "Vincular tarefas" do MS Project.
    pub fn vincular_em_sequencia(&mut self, codigos: &[String]) {
        use crate::cronograma::{escrever_vinculos, ler_vinculos, TipoVinculo, Vinculo};
        for par in codigos.windows(2) {
            let (antes, depois) = (par[0].trim(), par[1].trim());
            if let Some(it) = self.eap.iter_mut().find(|e| e.codigo.trim() == depois) {
                let mut v = ler_vinculos(&it.predecessoras);
                if !v.iter().any(|x| x.codigo == antes) {
                    v.push(Vinculo { codigo: antes.to_string(), tipo: TipoVinculo::TI, lag: 0 });
                    it.predecessoras = escrever_vinculos(&v);
                }
            }
        }
    }

    /// Remove todos os vínculos entre as linhas indicadas.
    pub fn desvincular(&mut self, codigos: &[String]) {
        use crate::cronograma::{escrever_vinculos, ler_vinculos};
        let set: std::collections::HashSet<&str> = codigos.iter().map(|c| c.trim()).collect();
        for it in self.eap.iter_mut().filter(|e| set.contains(e.codigo.trim())) {
            let v: Vec<_> = ler_vinculos(&it.predecessoras).into_iter().filter(|x| !set.contains(x.codigo.as_str())).collect();
            it.predecessoras = escrever_vinculos(&v);
        }
    }

    /// Quantas composições usam um insumo (para avisar antes de excluir).
    pub fn usos_do_insumo(&self, tipo: Tipo, codigo: &str) -> usize {
        self.composicoes.iter().filter(|c| c.tipo == tipo && c.insumo.trim() == codigo).count()
    }
}

fn salvar_em<T: Registro>(lista: &mut Vec<T>, json: Value, apos: Option<i64>,
                          renomeio: &mut Option<(String, String)>) -> Result<i64, ErroEdicao> {
    let mut novo: T = serde_json::from_value(json)?;
    if let Some(c) = novo.codigo() {
        let c = c.trim().to_string();
        if !c.is_empty() && lista.iter().any(|r| r.id() != novo.id() && r.codigo().map(str::trim) == Some(c.as_str())) {
            return Err(ErroEdicao::CodigoRepetido(c));
        }
    }
    let id = novo.id();
    if let Some(pos) = lista.iter().position(|r| r.id() == id && id != 0) {
        let antigo = lista[pos].codigo().map(|s| s.trim().to_string());
        let atual = novo.codigo().map(|s| s.trim().to_string());
        if let (Some(a), Some(n)) = (antigo, atual) {
            if a != n && !a.is_empty() {
                *renomeio = Some((a, n));
            }
        }
        lista[pos] = novo;
        Ok(id)
    } else {
        let novo_id = lista.iter().map(|r| r.id()).max().unwrap_or(0) + 1;
        novo.set_id(novo_id);
        let pos = apos.and_then(|a| lista.iter().position(|r| r.id() == a)).map(|p| p + 1).unwrap_or(lista.len());
        lista.insert(pos, novo);
        renumerar(lista);
        Ok(novo_id)
    }
}

fn renumerar<T: Registro>(lista: &mut [T]) {
    for (i, r) in lista.iter_mut().enumerate() {
        r.set_ordem(i as i64 + 1);
    }
}

/// Troca um nome inteiro numa expressão (não troca dentro de outros nomes).
fn trocar_palavra(texto: &str, antigo: &str, novo: &str) -> String {
    let eh_id = |c: char| c.is_alphanumeric() || c == '_';
    let mut out = String::new();
    let mut resto = texto;
    while let Some(pos) = resto.find(antigo) {
        let antes = resto[..pos].chars().last();
        let depois = resto[pos + antigo.len()..].chars().next();
        out.push_str(&resto[..pos]);
        if antes.map_or(true, |c| !eh_id(c)) && depois.map_or(true, |c| !eh_id(c)) {
            out.push_str(novo);
        } else {
            out.push_str(antigo);
        }
        resto = &resto[pos + antigo.len()..];
    }
    out.push_str(resto);
    out
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn troca_de_palavra_inteira() {
        assert_eq!(trocar_palavra("N_Torre*2+N_Torres", "N_Torre", "NT"), "NT*2+N_Torres");
    }
}
