//! Nivelamento de recursos (o "Redistribuir recursos" do MS Project / Eng Project).
//!
//! Quando uma função de mão de obra precisa de mais horas num dia do que as pessoas cadastradas com essa
//! função conseguem dar (pessoas × horas produtivas por dia), o nivelamento **atrasa** tarefas até caber.
//! O atraso fica em [`ItemEap::atraso_nivel`] (dias úteis), separado da duração e das restrições, para que
//! "Limpar nivelamento" volte exatamente ao plano anterior.
//!
//! Método (heurística serial, a mesma ideia do MS Project com prioridade "padrão"):
//! 1. zera os atrasos e programa a EAP;
//! 2. percorre as tarefas folha na ordem do início mais cedo (empate: menor folga primeiro, depois a ordem da EAP);
//! 3. para cada uma, reprograma (os atrasos já dados empurram as sucessoras) e procura o primeiro dia a partir do
//!    início atual em que a carga diária da tarefa cabe em todas as funções durante toda a duração;
//! 4. grava o atraso e soma a carga da tarefa no mapa de uso.
//!
//! Funções sem pessoas cadastradas não limitam (capacidade desconhecida). Tarefa que sozinha já passa da
//! capacidade não é atrasada (não adiantaria): fica avisada. Tarefas manuais, concluídas ou com restrição
//! rígida ("Iniciar em", "Terminar em") não são movidas.

use std::collections::HashMap;

use chrono::NaiveDate;
use serde::Serialize;

use crate::calc::{andamento_da_eap, calcular, calendario_do_projeto};
use crate::cronograma::programar_com;
use crate::modelo::*;

/// Limite de busca por dia livre (dias úteis) para uma tarefa: evita laço sem fim em projeto inviável.
const BUSCA_MAX: i64 = 2000;

/// O que o nivelamento fez.
#[derive(Debug, Clone, Default, Serialize)]
pub struct ResultadoNivelamento {
    /// Tarefas que receberam atraso.
    pub atrasadas: Vec<String>,
    /// Soma dos atrasos dados (dias úteis).
    pub dias: i64,
    /// Tarefas que não cabem nem sozinhas na capacidade (precisam de mais gente ou mais duração).
    pub nao_cabem: Vec<String>,
}

/// Zera todos os atrasos de nivelamento.
pub fn limpar(p: &mut Projeto) {
    for e in &mut p.eap {
        e.atraso_nivel = 0;
    }
}

/// Nivela os recursos do projeto (altera `atraso_nivel` das linhas da EAP).
pub fn nivelar(p: &mut Projeto, hoje: NaiveDate) -> ResultadoNivelamento {
    limpar(p);
    let r = calcular(p, hoje);
    let cal = calendario_do_projeto(p);
    let andamento = andamento_da_eap(p, &r.servicos);
    let horas_dia = p.config.horas_dia.max(0.0);

    // capacidade diária de cada função (índice igual ao de r.equipe.funcoes); 0 = sem limite
    let capacidade: Vec<f64> = r.equipe.funcoes.iter()
        .map(|f| p.pessoas.iter().filter(|pe| pe.funcao.trim() == f).count() as f64 * horas_dia)
        .collect();

    // tarefas que podem ser movidas, na ordem de prioridade
    let prog0 = programar_com(&p.eap, &cal, p.config.data_inicio, &andamento, Some(hoje));
    let tem_sub: std::collections::HashSet<String> = p.eap.iter().filter(|e| eh_sub(&e.codigo))
        .map(|e| etapa_de(&e.codigo).to_string()).collect();
    let mut ordem: Vec<usize> = (0..p.eap.len()).filter(|&i| {
        let e = &p.eap[i];
        let c = e.codigo.trim();
        !c.is_empty() && (eh_sub(c) || !tem_sub.contains(c))
    }).collect();
    ordem.sort_by_key(|&i| (prog0[i].s, prog0[i].folga_total, i));

    let mut carga: HashMap<(usize, i64), f64> = HashMap::new();
    let mut res = ResultadoNivelamento::default();
    for &i in &ordem {
        let prog = programar_com(&p.eap, &cal, p.config.data_inicio, &andamento, Some(hoje));
        let (s, f) = (prog[i].s, prog[i].f);
        let d = f - s;
        // carga diária da tarefa por função
        let por_dia: Vec<(usize, f64)> = r.equipe.linhas.get(i).map(|l| {
            l.hh.iter().enumerate().filter(|(_, h)| **h > 0.0)
                .map(|(k, h)| (k, h / d.max(1) as f64)).collect()
        }).unwrap_or_default();
        if d <= 0 || por_dia.is_empty() {
            continue;
        }
        let e = &p.eap[i];
        let codigo = e.codigo.clone();
        let fixa = e.manual || andamento[i].inicio_real.is_some()
            || matches!(e.restricao.as_str(), "Iniciar em" | "Terminar em");
        // não cabe nem sozinha?
        let estoura = por_dia.iter().any(|&(k, h)| capacidade[k] > 0.0 && h > capacidade[k] + 1e-6);
        if estoura {
            res.nao_cabem.push(codigo.clone());
        }
        let cabe = |ini: i64, carga: &HashMap<(usize, i64), f64>| {
            (ini..ini + d).all(|dia| por_dia.iter().all(|&(k, h)| {
                capacidade[k] <= 0.0 || carga.get(&(k, dia)).copied().unwrap_or(0.0) + h <= capacidade[k] + 1e-6
            }))
        };
        let mut ini = s;
        if !fixa && !estoura {
            while !cabe(ini, &carga) && ini - s < BUSCA_MAX {
                ini += 1;
            }
            if ini - s >= BUSCA_MAX {
                ini = s;
            }
        }
        if ini > s {
            p.eap[i].atraso_nivel = ini - s;
            res.atrasadas.push(codigo);
            res.dias += ini - s;
        }
        for dia in ini..ini + d {
            for &(k, h) in &por_dia {
                *carga.entry((k, dia)).or_insert(0.0) += h;
            }
        }
    }
    res
}
