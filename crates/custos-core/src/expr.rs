//! Avaliação das expressões de quantidade e coeficiente.
//!
//! Aceita números (`20`, `1,5` ou `1.5`), operações (`+ - * / ^`, parênteses) e parâmetros do
//! projeto (`N_Torre*87.5`). Um `=` inicial é ignorado (hábito de quem vem do Excel).
//! Funções disponíveis: as do `evalexpr` (`min`, `max`, `floor`, `round`, `ceil`…).

use std::collections::HashMap;

use evalexpr::{ContextWithMutableVariables, HashMapContext, Value};

use crate::modelo::Parametro;

/// Contexto com os parâmetros já avaliados.
#[derive(Debug, Default, Clone)]
pub struct Contexto {
    valores: HashMap<String, f64>,
    ctx: HashMapContext,
}

impl Contexto {
    /// Avalia os parâmetros em ordem. Cada um pode usar os anteriores.
    /// Retorna o contexto e a lista de avisos (parâmetros inválidos valem 0).
    pub fn novo(parametros: &[Parametro]) -> (Self, Vec<String>) {
        let mut c = Contexto::default();
        let mut avisos = Vec::new();
        let mut ordenados: Vec<&Parametro> = parametros.iter().collect();
        ordenados.sort_by_key(|p| p.ordem);
        for p in ordenados {
            let nome = p.nome.trim();
            if nome.is_empty() {
                continue;
            }
            let v = match c.avaliar(&p.valor) {
                Ok(v) => v,
                Err(e) => {
                    avisos.push(format!("Parâmetro {nome}: {e}"));
                    0.0
                }
            };
            c.definir(nome, v);
        }
        (c, avisos)
    }

    fn definir(&mut self, nome: &str, v: f64) {
        self.valores.insert(nome.to_string(), v);
        // nomes inválidos para o evalexpr são ignorados (o aviso aparece ao usar)
        let _ = self.ctx.set_value(nome.to_string(), Value::Float(v));
    }

    pub fn valor(&self, nome: &str) -> Option<f64> {
        self.valores.get(nome).copied()
    }

    /// Avalia uma expressão. Texto vazio vale 0.
    pub fn avaliar(&self, texto: &str) -> Result<f64, String> {
        let t = normalizar(texto);
        if t.is_empty() {
            return Ok(0.0);
        }
        // atalho para número simples (caso mais comum)
        if let Ok(v) = t.parse::<f64>() {
            return Ok(v);
        }
        match evalexpr::eval_with_context(&t, &self.ctx) {
            Ok(Value::Float(f)) => Ok(f),
            Ok(Value::Int(i)) => Ok(i as f64),
            Ok(outro) => Err(format!("resultado não numérico ({outro})")),
            Err(e) => Err(traduzir_erro(&t, e)),
        }
    }

    /// Avalia e devolve 0 em caso de erro, registrando o aviso.
    pub fn avaliar_ou_zero(&self, texto: &str, onde: &str, avisos: &mut Vec<String>) -> f64 {
        match self.avaliar(texto) {
            Ok(v) => v,
            Err(e) => {
                avisos.push(format!("{onde}: expressão \"{texto}\" inválida — {e}"));
                0.0
            }
        }
    }
}

/// Tira o `=` inicial e troca vírgula decimal por ponto (quando não há chamada de função).
fn normalizar(texto: &str) -> String {
    let t = texto.trim().trim_start_matches('=').trim();
    let t = if t.contains('(') { t.to_string() } else { t.replace(',', ".") };
    // evalexpr trata "2/4" como divisão inteira se ambos forem inteiros: força ponto flutuante
    forcar_float(&t)
}

/// Acrescenta ".0" a literais inteiros para que a divisão seja sempre decimal.
fn forcar_float(t: &str) -> String {
    let mut out = String::with_capacity(t.len() + 8);
    let chars: Vec<char> = t.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let anterior_ident = i > 0 && (chars[i - 1].is_alphanumeric() || chars[i - 1] == '_' || chars[i - 1] == '.');
        if c.is_ascii_digit() && !anterior_ident {
            let ini = i;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                i += 1;
            }
            let num: String = chars[ini..i].iter().collect();
            out.push_str(&num);
            if !num.contains('.') {
                out.push_str(".0");
            }
            continue;
        }
        out.push(c);
        i += 1;
    }
    out
}

fn traduzir_erro(t: &str, e: evalexpr::EvalexprError) -> String {
    use evalexpr::EvalexprError as E;
    match e {
        E::VariableIdentifierNotFound(v) => format!("parâmetro \"{v}\" não existe"),
        E::FunctionIdentifierNotFound(f) => format!("função \"{f}\" não existe"),
        _ => format!("não foi possível calcular \"{t}\""),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn p(ordem: i64, nome: &str, valor: &str) -> Parametro {
        Parametro { id: ordem, ordem, nome: nome.into(), descricao: String::new(), valor: valor.into() }
    }

    #[test]
    fn numeros_e_parametros() {
        let (c, av) = Contexto::novo(&[p(1, "N_Torre", "20"), p(2, "Altura", "N_Torre*1,508")]);
        assert!(av.is_empty());
        assert_eq!(c.avaliar("=N_Torre").unwrap(), 20.0);
        assert!((c.avaliar("Altura+15").unwrap() - 45.16).abs() < 1e-9);
        assert_eq!(c.avaliar("1,5").unwrap(), 1.5);
        assert_eq!(c.avaliar("1/4").unwrap(), 0.25);
        assert_eq!(c.avaliar("").unwrap(), 0.0);
        assert!(c.avaliar("X_nao*2").is_err());
    }
}
