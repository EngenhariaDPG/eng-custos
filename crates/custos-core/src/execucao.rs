//! Execução do projeto: tarefas, pré-requisitos, ferramentas, qualificações, EPIs, pessoas,
//! apontamentos de realizado e valor agregado (planejado x realizado).
//!
//! Cada **serviço é uma tarefa**. Ele herda as datas planejadas da sua sub-etapa e fica:
//! - **Bloqueado** quando há pendências (pré-requisito manual não atendido, material não recebido,
//!   terceiro não contratado, predecessora não concluída, falta de pessoa qualificada, falta de
//!   ferramenta ou calibração vencida);
//! - **Liberado** quando não há pendências e ainda não começou;
//! - **Em andamento**, **Pausado** ou **Concluído** conforme o status informado.
//!
//! Valor agregado (sobre o custo direto dos serviços):
//! - ONT (orçamento no término) = custo da linha de base, ou o custo atual se não houver base;
//! - VP (valor planejado até hoje) = ONT × fração dos dias úteis planejados já decorridos;
//! - VA (valor agregado) = ONT × % concluído;
//! - CR (custo real) = soma dos apontamentos;
//! - IDC = VA ÷ CR · IDP = VA ÷ VP · ENT (estimativa no término) = CR + (ONT − VA) ÷ IDC.

use std::collections::{HashMap, HashSet};

use chrono::{Datelike, Duration, NaiveDate};
use serde::Serialize;

use crate::calc::{custo_hora_eq, custo_hora_mo, Resultado};
use crate::datas::Calendario;
use crate::modelo::*;

#[derive(Debug, Clone, Default, Serialize)]
pub struct Pendencia {
    /// Pré-requisito, Material, Terceiro, Predecessora, Qualificação, Ferramenta.
    pub tipo: String,
    pub descricao: String,
    /// Prazo para resolver (normalmente o início planejado do serviço).
    pub prazo: Option<NaiveDate>,
    /// true = cadastrado pelo usuário; false = detectado automaticamente.
    pub manual: bool,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ExecServ {
    pub id: i64,
    pub ini_plan: Option<NaiveDate>,
    pub fim_plan: Option<NaiveDate>,
    /// Bloqueado, Liberado, Em andamento, Pausado ou Concluído.
    pub status: String,
    pub pendencias: Vec<Pendencia>,
    pub atrasado: bool,
    pub horas_reais: f64,
    pub custo_real: f64,
    /// Orçamento no término (linha de base ou custo atual).
    pub ont: f64,
    pub vp: f64,
    pub va: f64,
    pub base_ini: Option<NaiveDate>,
    pub base_fim: Option<NaiveDate>,
    /// Dias úteis entre o fim da linha de base e o fim atual (positivo = atraso).
    pub desvio_prazo: i64,
    /// Ferramentas, qualificações e EPIs exigidos (códigos), para exibição.
    pub ferramentas: Vec<String>,
    pub qualificacoes: Vec<String>,
    pub epis: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ExecFerramenta {
    pub id: i64,
    /// Demanda simultânea por semana (mesma ordem de `Resultado::semanas`).
    pub demanda: Vec<f64>,
    pub demanda_max: f64,
    pub semanas_em_falta: Vec<NaiveDate>,
    pub servicos: Vec<String>,
    pub calibracao_vencida: bool,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ExecEpi {
    pub id: i64,
    pub servicos: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ExecQualificacao {
    pub id: i64,
    pub servicos: Vec<String>,
    /// Pessoas com a qualificação válida hoje.
    pub pessoas_validas: usize,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ExecPessoa {
    pub id: i64,
    pub custo_hora: f64,
    pub horas_apontadas: f64,
    pub custo_apontado: f64,
    pub tarefas_responsavel: usize,
    pub qualificacoes_vencidas: usize,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ExecPessoaQualif {
    pub id: i64,
    /// Válida, Vence em 30 dias, Vencida.
    pub situacao: String,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ExecApontamento {
    pub id: i64,
    pub valor: f64,
    pub automatico: bool,
    pub ok: bool,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ExecPreReq {
    pub id: i64,
    pub prazo: Option<NaiveDate>,
    pub atrasado: bool,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct SemanaExec {
    pub inicio: NaiveDate,
    /// Valor planejado acumulado até a sexta-feira da semana.
    pub vp_acum: f64,
    /// Custo real acumulado até a sexta-feira da semana.
    pub cr_acum: f64,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ResumoExec {
    pub hoje: Option<NaiveDate>,
    pub tem_base: bool,
    pub n_tarefas: usize,
    pub por_status: Vec<(String, usize)>,
    pub bloqueadas: usize,
    pub atrasadas: usize,
    pub pct_fisico: f64,
    pub ont: f64,
    pub vp: f64,
    pub va: f64,
    pub cr: f64,
    pub idc: f64,
    pub idp: f64,
    pub ent: f64,
    pub horas_reais: f64,
    pub pendencias: usize,
    pub ferramentas_em_falta: usize,
    pub qualificacoes_faltando: usize,
    pub desvio_prazo: i64,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Execucao {
    pub servicos: Vec<ExecServ>,
    pub ferramentas: Vec<ExecFerramenta>,
    pub qualificacoes: Vec<ExecQualificacao>,
    pub epis: Vec<ExecEpi>,
    pub pessoas: Vec<ExecPessoa>,
    pub pessoa_qualificacoes: Vec<ExecPessoaQualif>,
    pub apontamentos: Vec<ExecApontamento>,
    pub pre_requisitos: Vec<ExecPreReq>,
    pub semanas: Vec<SemanaExec>,
    pub resumo: ResumoExec,
}

/// Calcula a execução a partir do projeto e do resultado do planejamento.
pub fn calcular(p: &Projeto, r: &Resultado, cal: &Calendario, hoje: NaiveDate) -> Execucao {
    // ---- datas planejadas de cada serviço (as da sua sub-etapa) ----
    let datas_eap: HashMap<&str, (Option<NaiveDate>, Option<NaiveDate>)> = p.eap.iter().zip(r.eap.iter())
        .map(|(e, c)| (e.codigo.trim(), (c.ini, c.fim))).collect();
    let plano = |s: &Servico| datas_eap.get(s.sub.trim()).copied().unwrap_or((None, None));
    let concluido = |s: &Servico| s.status == "Concluído" || s.pct >= 0.9999;

    // ---- apontamentos (custo real) ----
    let cfg = &p.config;
    let pessoas: HashMap<&str, &Pessoa> = p.pessoas.iter().map(|x| (x.codigo.trim(), x)).collect();
    let funcoes: HashMap<&str, &MaoObra> = p.mao_obra.iter().map(|x| (x.codigo.trim(), x)).collect();
    let preco_recurso = |t: Tipo, cod: &str| -> Option<f64> {
        let cod = cod.trim();
        match t {
            Tipo::MaoObra => {
                // pessoa -> função -> custo-hora; aceita também o código da função direto
                let f = pessoas.get(cod).map(|pe| pe.funcao.trim()).unwrap_or(cod);
                funcoes.get(f).map(|m| custo_hora_mo(m, cfg))
            }
            Tipo::Equipamento => p.equipamentos.iter().find(|e| e.codigo.trim() == cod).map(|e| custo_hora_eq(e, cfg)),
            Tipo::Material => p.materiais.iter().find(|e| e.codigo.trim() == cod).map(|e| e.preco),
            Tipo::Consumivel => p.consumiveis.iter().find(|e| e.codigo.trim() == cod).map(|e| e.preco),
            Tipo::Terceiro => p.terceiros.iter().find(|e| e.codigo.trim() == cod).map(|e| e.preco),
        }
    };
    let mut real_serv: HashMap<&str, (f64, f64)> = HashMap::new(); // custo, horas
    let mut real_pessoa: HashMap<&str, (f64, f64)> = HashMap::new();
    let apontamentos: Vec<ExecApontamento> = p.apontamentos.iter().map(|a| {
        let auto = a.valor == 0.0;
        let preco = preco_recurso(a.tipo, &a.recurso);
        let valor = if auto { a.quantidade * preco.unwrap_or(0.0) } else { a.valor };
        let e = real_serv.entry(a.servico.trim()).or_default();
        e.0 += valor;
        if a.tipo == Tipo::MaoObra {
            e.1 += a.quantidade;
            let ep = real_pessoa.entry(a.recurso.trim()).or_default();
            ep.0 += valor;
            ep.1 += a.quantidade;
        }
        ExecApontamento { id: a.id, valor, automatico: auto, ok: !auto || preco.is_some() }
    }).collect();

    // ---- qualificações das pessoas ----
    let pessoa_qualificacoes: Vec<ExecPessoaQualif> = p.pessoa_qualificacoes.iter().map(|q| {
        let situacao = match q.valido_ate {
            Some(d) if d < hoje => "Vencida",
            Some(d) if d < hoje + Duration::days(30) => "Vence em 30 dias",
            _ => "Válida",
        };
        ExecPessoaQualif { id: q.id, situacao: situacao.into() }
    }).collect();
    // pessoas qualificadas numa data
    let qualificados = |qual: &str, data: NaiveDate| -> usize {
        let mut set = HashSet::new();
        for q in &p.pessoa_qualificacoes {
            if q.qualificacao.trim() == qual && q.valido_ate.map_or(true, |v| v >= data) {
                set.insert(q.pessoa.trim());
            }
        }
        set.len()
    };

    // ---- demanda semanal de ferramentas ----
    let semanas: Vec<NaiveDate> = r.semanas.iter().map(|s| s.inicio).collect();
    let ativa = |ini: Option<NaiveDate>, fim: Option<NaiveDate>, seg: NaiveDate| match (ini, fim) {
        (Some(a), Some(b)) => a <= seg + Duration::days(6) && b >= seg,
        _ => false,
    };
    let serv_por_cod: HashMap<&str, &Servico> = p.servicos.iter().map(|s| (s.codigo.trim(), s)).collect();
    let mut ferramentas: Vec<ExecFerramenta> = p.ferramentas.iter().map(|f| {
        let mut demanda = vec![0.0; semanas.len()];
        let mut servicos = Vec::new();
        let mut fim_uso: Option<NaiveDate> = None;
        for rq in p.requisitos.iter().filter(|x| x.tipo == TipoRequisito::Ferramenta && x.codigo.trim() == f.codigo.trim()) {
            let Some(s) = serv_por_cod.get(rq.servico.trim()) else { continue };
            servicos.push(s.codigo.clone());
            if concluido(s) {
                continue;
            }
            let (ini, fim) = plano(s);
            fim_uso = fim_uso.max(fim);
            for (k, &seg) in semanas.iter().enumerate() {
                if ativa(ini, fim, seg) {
                    demanda[k] += rq.quantidade.max(0.0);
                }
            }
        }
        let disponivel = f.quantidade as f64;
        let semanas_em_falta = semanas.iter().zip(demanda.iter())
            .filter(|(_, &d)| d > disponivel + 1e-9).map(|(&s, _)| s).collect();
        let calibracao_vencida = match (f.calibracao_ate, fim_uso) {
            (Some(c), Some(u)) => c < u,
            (Some(c), None) => c < hoje,
            _ => false,
        };
        ExecFerramenta {
            id: f.id, demanda_max: demanda.iter().cloned().fold(0.0, f64::max), demanda, semanas_em_falta,
            servicos, calibracao_vencida,
        }
    }).collect();
    let ferr_por_cod: HashMap<&str, usize> = p.ferramentas.iter().enumerate().map(|(i, f)| (f.codigo.trim(), i)).collect();

    // ---- pendências e status de cada serviço ----
    let mat_por_cod: HashMap<&str, &Material> = p.materiais.iter().map(|m| (m.codigo.trim(), m)).collect();
    let ter_por_cod: HashMap<&str, &Terceiro> = p.terceiros.iter().map(|m| (m.codigo.trim(), m)).collect();
    let eap_por_cod: HashMap<&str, &ItemEap> = p.eap.iter().map(|e| (e.codigo.trim(), e)).collect();
    let base_serv: HashMap<&str, &LinhaBase> = p.linha_base.iter().filter(|b| b.nivel == "Serviço")
        .map(|b| (b.codigo.trim(), b)).collect();
    let tem_base = cfg.linha_base_em.is_some() && !base_serv.is_empty();
    let mut qualificacoes_faltando = 0;

    let mut servicos = Vec::with_capacity(p.servicos.len());
    for (i, s) in p.servicos.iter().enumerate() {
        let cod = s.codigo.trim();
        let (ini, fim) = plano(s);
        let mut pend = Vec::new();
        let feito = concluido(s);
        if !feito {
            // 1) pré-requisitos manuais
            for pr in p.pre_requisitos.iter().filter(|x| x.servico.trim() == cod && !x.atendido) {
                pend.push(Pendencia { tipo: format!("Pré-requisito ({})", if pr.tipo.is_empty() { "Outro" } else { &pr.tipo }),
                                      descricao: pr.descricao.clone(), prazo: pr.prazo.or(ini), manual: true });
            }
            // 2) materiais e terceiros usados nas composições
            let mut vistos = HashSet::new();
            for (c, cc) in p.composicoes.iter().zip(r.composicoes.iter()) {
                if c.servico.trim() != cod || cc.qtd_total <= 0.0 || !vistos.insert((c.tipo, c.insumo.trim())) {
                    continue;
                }
                match c.tipo {
                    Tipo::Material => if let Some(m) = mat_por_cod.get(c.insumo.trim()) {
                        if !m.recebido {
                            pend.push(Pendencia { tipo: "Material".into(),
                                descricao: format!("{} {} não recebido", m.codigo, m.descricao), prazo: ini, manual: false });
                        }
                    },
                    Tipo::Terceiro => if let Some(t) = ter_por_cod.get(c.insumo.trim()) {
                        if !t.contratado {
                            pend.push(Pendencia { tipo: "Terceiro".into(),
                                descricao: format!("{} {} não contratado", t.codigo, t.servico), prazo: ini, manual: false });
                        }
                    },
                    _ => {}
                }
            }
            // 3) predecessoras da sub-etapa não concluídas
            if let Some(it) = eap_por_cod.get(s.sub.trim()) {
                let vinc = crate::cronograma::vinculos_do_item(it);
                for pred in vinc.iter().map(|v| v.codigo.as_str()) {
                    let abertos = p.servicos.iter().filter(|o| {
                        (o.sub.trim() == pred || (!eh_sub(pred) && etapa_de(o.sub.trim()) == pred)) && !concluido(o)
                    }).count();
                    if abertos > 0 {
                        pend.push(Pendencia { tipo: "Predecessora".into(),
                            descricao: format!("{pred} com {abertos} serviço(s) não concluído(s)"), prazo: ini, manual: false });
                    }
                }
            }
            // 4) requisitos: qualificações e ferramentas
            for rq in p.requisitos.iter().filter(|x| x.servico.trim() == cod) {
                match rq.tipo {
                    TipoRequisito::Qualificacao => {
                        let precisa = rq.quantidade.max(1.0).round() as usize;
                        let tem = qualificados(rq.codigo.trim(), fim.unwrap_or(hoje));
                        if tem < precisa {
                            qualificacoes_faltando += 1;
                            pend.push(Pendencia { tipo: "Qualificação".into(),
                                descricao: format!("{}: {} pessoa(s) com validade até o fim do serviço, precisa de {}",
                                                   rq.codigo, tem, precisa), prazo: ini, manual: false });
                        }
                    }
                    TipoRequisito::Ferramenta => if let Some(&k) = ferr_por_cod.get(rq.codigo.trim()) {
                        let ef = &ferramentas[k];
                        let f = &p.ferramentas[k];
                        let falta: Vec<String> = semanas.iter().enumerate()
                            .filter(|(w, &seg)| ativa(ini, fim, seg) && ef.demanda[*w] > f.quantidade as f64 + 1e-9)
                            .map(|(w, seg)| format!("{} (precisa {}, tem {})", seg.format("%d/%m"), ef.demanda[w], f.quantidade))
                            .collect();
                        if !falta.is_empty() {
                            pend.push(Pendencia { tipo: "Ferramenta".into(),
                                descricao: format!("{} {} em falta na(s) semana(s) {}", f.codigo, f.descricao, falta.join(", ")),
                                prazo: ini, manual: false });
                        }
                        if ef.calibracao_vencida {
                            pend.push(Pendencia { tipo: "Ferramenta".into(),
                                descricao: format!("{} {}: calibração vence antes do fim do serviço", f.codigo, f.descricao),
                                prazo: ini, manual: false });
                        }
                    },
                    TipoRequisito::Epi => {}
                }
            }
        }
        let status = if feito {
            "Concluído".to_string()
        } else if s.status == "Em andamento" || s.status == "Pausado" {
            s.status.clone()
        } else if !pend.is_empty() {
            "Bloqueado".into()
        } else {
            "Liberado".into()
        };
        let atrasado = !feito && match (ini, fim) {
            (_, Some(f)) if f < hoje => true,
            (Some(a), _) if a < hoje && status != "Em andamento" => true,
            _ => false,
        };
        // valor agregado
        let (custo_real, horas_reais) = real_serv.get(cod).copied().unwrap_or_default();
        let base = base_serv.get(cod);
        let ont = base.map(|b| b.custo).unwrap_or(r.servicos[i].total);
        let (bi, bf) = base.map(|b| (b.ini, b.fim)).unwrap_or((ini, fim));
        let vp = ont * fracao_planejada(cal, bi, bf, hoje);
        let va = ont * s.pct.clamp(0.0, 1.0);
        let desvio_prazo = match (bf, fim) {
            (Some(b), Some(f)) if f > b => cal.dias_uteis(b, f) - 1,
            (Some(b), Some(f)) if f < b => -(cal.dias_uteis(f, b) - 1),
            _ => 0,
        };
        let req = |t: TipoRequisito| p.requisitos.iter().filter(|x| x.servico.trim() == cod && x.tipo == t)
            .map(|x| x.codigo.clone()).collect::<Vec<_>>();
        servicos.push(ExecServ {
            id: s.id, ini_plan: ini, fim_plan: fim, status, pendencias: pend, atrasado, horas_reais, custo_real,
            ont, vp, va, base_ini: base.and(bi), base_fim: base.and(bf), desvio_prazo,
            ferramentas: req(TipoRequisito::Ferramenta), qualificacoes: req(TipoRequisito::Qualificacao),
            epis: req(TipoRequisito::Epi),
        });
    }

    // ---- listas auxiliares ----
    let servicos_com = |t: TipoRequisito, cod: &str| p.requisitos.iter()
        .filter(|x| x.tipo == t && x.codigo.trim() == cod.trim()).map(|x| x.servico.clone()).collect::<Vec<_>>();
    let qualificacoes = p.qualificacoes.iter().map(|q| ExecQualificacao {
        id: q.id, servicos: servicos_com(TipoRequisito::Qualificacao, &q.codigo),
        pessoas_validas: qualificados(q.codigo.trim(), hoje),
    }).collect();
    let epis = p.epis.iter().map(|e| ExecEpi { id: e.id, servicos: servicos_com(TipoRequisito::Epi, &e.codigo) }).collect();
    let pessoas_calc = p.pessoas.iter().map(|pe| {
        let (custo, horas) = real_pessoa.get(pe.codigo.trim()).copied().unwrap_or_default();
        ExecPessoa {
            id: pe.id,
            custo_hora: funcoes.get(pe.funcao.trim()).map(|m| custo_hora_mo(m, cfg)).unwrap_or(0.0),
            horas_apontadas: horas,
            custo_apontado: custo,
            tarefas_responsavel: p.servicos.iter().filter(|s| s.responsavel.trim() == pe.codigo.trim()).count(),
            qualificacoes_vencidas: p.pessoa_qualificacoes.iter()
                .filter(|q| q.pessoa.trim() == pe.codigo.trim() && q.valido_ate.is_some_and(|d| d < hoje)).count(),
        }
    }).collect();
    let pre_requisitos = p.pre_requisitos.iter().map(|pr| {
        let prazo = pr.prazo.or_else(|| serv_por_cod.get(pr.servico.trim()).and_then(|s| plano(s).0));
        ExecPreReq { id: pr.id, prazo, atrasado: !pr.atendido && prazo.is_some_and(|d| d < hoje) }
    }).collect();

    // ---- curva planejado x realizado ----
    let semanas_exec = semanas.iter().map(|&seg| {
        let sexta = seg + Duration::days(6);
        let vp_acum = servicos.iter().map(|e| e.ont * fracao_planejada(cal, e.base_ini.or(e.ini_plan),
                                                                         e.base_fim.or(e.fim_plan), sexta)).sum();
        let cr_acum = p.apontamentos.iter().zip(apontamentos.iter())
            .filter(|(a, _)| a.data.is_some_and(|d| d <= sexta)).map(|(_, e)| e.valor).sum();
        SemanaExec { inicio: seg, vp_acum, cr_acum }
    }).collect();

    // ---- resumo ----
    let soma = |f: fn(&ExecServ) -> f64| servicos.iter().map(f).sum::<f64>();
    let (ont, vp, va) = (soma(|e| e.ont), soma(|e| e.vp), soma(|e| e.va));
    let cr: f64 = apontamentos.iter().map(|a| a.valor).sum();
    let idc = if cr > 0.0 { va / cr } else { 0.0 };
    let idp = if vp > 0.0 { va / vp } else { 0.0 };
    let mut por_status: Vec<(String, usize)> = ["Bloqueado", "Liberado", "Em andamento", "Pausado", "Concluído"]
        .iter().map(|s| (s.to_string(), servicos.iter().filter(|e| e.status == *s).count())).collect();
    por_status.retain(|(_, n)| *n > 0);
    for f in ferramentas.iter_mut() {
        f.servicos.sort();
        f.servicos.dedup();
    }
    let base_fim_proj = p.linha_base.iter().filter(|b| b.nivel == "EAP").filter_map(|b| b.fim).max();
    let resumo = ResumoExec {
        hoje: Some(hoje),
        tem_base,
        n_tarefas: p.servicos.iter().filter(|s| !s.codigo.trim().is_empty()).count(),
        por_status,
        bloqueadas: servicos.iter().filter(|e| e.status == "Bloqueado").count(),
        atrasadas: servicos.iter().filter(|e| e.atrasado).count(),
        pct_fisico: if ont > 0.0 { va / ont } else { 0.0 },
        ont, vp, va, cr, idc, idp,
        ent: if idc > 0.0 { cr + (ont - va) / idc } else { ont },
        horas_reais: servicos.iter().map(|e| e.horas_reais).sum(),
        pendencias: servicos.iter().map(|e| e.pendencias.len()).sum(),
        ferramentas_em_falta: ferramentas.iter().filter(|f| !f.semanas_em_falta.is_empty() || f.calibracao_vencida).count(),
        qualificacoes_faltando,
        desvio_prazo: match (base_fim_proj, r.resumo.data_fim) {
            (Some(b), Some(f)) if f > b => cal.dias_uteis(b, f) - 1,
            (Some(b), Some(f)) if f < b => -(cal.dias_uteis(f, b) - 1),
            _ => 0,
        },
    };

    Execucao {
        servicos, ferramentas, qualificacoes, epis, pessoas: pessoas_calc, pessoa_qualificacoes, apontamentos,
        pre_requisitos, semanas: semanas_exec, resumo,
    }
}

/// Fração do trabalho planejado até a data (por dias úteis).
fn fracao_planejada(cal: &Calendario, ini: Option<NaiveDate>, fim: Option<NaiveDate>, data: NaiveDate) -> f64 {
    match (ini, fim) {
        (Some(a), Some(b)) => {
            if data < a {
                0.0
            } else if data >= b {
                1.0
            } else {
                cal.dias_uteis(a, data) as f64 / cal.dias_uteis(a, b).max(1) as f64
            }
        }
        _ => 0.0,
    }
}

impl Projeto {
    /// Congela o planejamento atual como linha de base (datas, custos e HH de cada linha da EAP e serviço).
    pub fn salvar_linha_base(&mut self, r: &Resultado, hoje: NaiveDate) {
        let mut base = Vec::new();
        let mut id = 1;
        for (e, c) in self.eap.iter().zip(r.eap.iter()) {
            base.push(LinhaBase { id, ordem: id, nivel: "EAP".into(), codigo: e.codigo.clone(), ini: c.ini, fim: c.fim,
                                  custo: c.total, hh: c.hh });
            id += 1;
        }
        let datas: HashMap<&str, (Option<NaiveDate>, Option<NaiveDate>)> = self.eap.iter().zip(r.eap.iter())
            .map(|(e, c)| (e.codigo.trim(), (c.ini, c.fim))).collect();
        for (s, c) in self.servicos.iter().zip(r.servicos.iter()) {
            let (ini, fim) = datas.get(s.sub.trim()).copied().unwrap_or((None, None));
            base.push(LinhaBase { id, ordem: id, nivel: "Serviço".into(), codigo: s.codigo.clone(), ini, fim,
                                  custo: c.total, hh: c.hh });
            id += 1;
        }
        self.linha_base = base;
        self.config.linha_base_em = Some(hoje);
    }

    /// Remove a linha de base.
    pub fn limpar_linha_base(&mut self) {
        self.linha_base.clear();
        self.config.linha_base_em = None;
    }
}

/// Segunda-feira de referência (usada pela interface para marcar "hoje" nos gráficos).
pub fn semana_de(d: NaiveDate) -> NaiveDate {
    d - Duration::days(d.weekday().num_days_from_monday() as i64)
}
