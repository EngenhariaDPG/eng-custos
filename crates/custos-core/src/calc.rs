//! Motor de cálculo: transforma um [`Projeto`] em um [`Resultado`].
//!
//! Faz em Rust o que as fórmulas da planilha faziam:
//! 1. avalia parâmetros e expressões;
//! 2. calcula o preço efetivo de cada insumo (custo-hora de mão de obra e de equipamentos);
//! 3. custeia cada composição e soma por serviço (+ lançamentos diretos);
//! 4. calcula o cronograma (dias úteis, predecessoras, defasagem) — aqui a predecessora pode estar
//!    em qualquer posição da lista; ciclos são detectados e avisados;
//! 5. consolida custos, HH e horas-máquina por sub-etapa e etapa;
//! 6. monta a equipe necessária, o consumo de cada insumo e as datas de compra;
//! 7. fecha o resumo (indiretos, contingência, lote, preço) e a distribuição semanal (curva S).
//!
//! O cálculo é puro (não lê nem grava arquivo) e roda em milissegundos, então a interface pode
//! recalcular tudo a cada edição.

use std::collections::{HashMap, HashSet};

use chrono::NaiveDate;
use serde::Serialize;

use crate::datas::{segunda, Calendario};
use crate::expr::Contexto;
use crate::modelo::*;

// ---------------------------------------------------------------------------------------------
// Estruturas de resultado (enviadas para a interface)
// ---------------------------------------------------------------------------------------------

/// Custos separados por natureza.
#[derive(Debug, Clone, Copy, Default, Serialize, PartialEq)]
pub struct Custos {
    pub mat: f64,
    pub con: f64,
    pub mo: f64,
    pub eq: f64,
    pub ter: f64,
}

impl Custos {
    pub fn total(&self) -> f64 {
        self.mat + self.con + self.mo + self.eq + self.ter
    }
    fn somar_tipo(&mut self, t: Tipo, v: f64) {
        match t {
            Tipo::Material => self.mat += v,
            Tipo::Consumivel => self.con += v,
            Tipo::MaoObra => self.mo += v,
            Tipo::Equipamento => self.eq += v,
            Tipo::Terceiro => self.ter += v,
        }
    }
    fn somar(&mut self, o: &Custos) {
        self.mat += o.mat;
        self.con += o.con;
        self.mo += o.mo;
        self.eq += o.eq;
        self.ter += o.ter;
    }
    fn escalar(&self, f: f64) -> Custos {
        Custos { mat: self.mat * f, con: self.con * f, mo: self.mo * f, eq: self.eq * f, ter: self.ter * f }
    }
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct CalcComp {
    pub id: i64,
    pub descricao: String,
    pub un: String,
    pub coef: f64,
    pub qtd_servico: f64,
    pub qtd_total: f64,
    pub preco: f64,
    pub total: f64,
    pub sub: String,
    pub etapa: String,
    /// Falso quando o serviço ou o insumo não existem.
    pub ok: bool,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct CalcServ {
    pub id: i64,
    pub etapa: String,
    pub qtd: f64,
    pub custos: Custos,
    pub total: f64,
    pub unitario: f64,
    pub hh: f64,
    pub hm: f64,
    pub ok: bool,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct CalcEap {
    pub id: i64,
    pub sub: bool,
    pub etapa: String,
    pub ini: Option<NaiveDate>,
    pub fim: Option<NaiveDate>,
    pub dias_uteis: i64,
    pub custos: Custos,
    pub total: f64,
    pub pct: f64,
    pub hh: f64,
    pub hm: f64,
    pub pessoas: i64,
    pub avisos: Vec<String>,
    // ---- cronograma (caminho crítico) ----
    pub ini_tarde: Option<NaiveDate>,
    pub fim_tarde: Option<NaiveDate>,
    pub folga_total: i64,
    pub folga_livre: i64,
    pub critico: bool,
    pub marco: bool,
    /// Percentual concluído da linha (média dos serviços ponderada pelo custo; sem custo, pela contagem).
    pub concluido: f64,
    /// Dias úteis numerados a partir do início do projeto (usados pelo Gantt e pela rede).
    pub s: i64,
    pub f: i64,
}

/// Consumo de um insumo no projeto (cadastros e compras).
#[derive(Debug, Clone, Default, Serialize)]
pub struct CalcInsumo {
    pub id: i64,
    pub codigo: String,
    /// Preço/custo unitário efetivo (custo-hora para mão de obra e equipamentos).
    pub custo_unit: f64,
    pub qtd: f64,
    pub valor: f64,
    pub peso_total: f64,
    pub necessario: Option<NaiveDate>,
    pub pedir_ate: Option<NaiveDate>,
    /// "OK", "Pedir já" ou "Atrasado" (comparado com a data de hoje).
    pub situacao: String,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct LinhaEquipe {
    pub id: i64,
    /// HH por função, na ordem de `Equipe::funcoes`.
    pub hh: Vec<f64>,
    pub pessoas: Vec<i64>,
    pub total_pessoas: i64,
    /// Horas por equipamento, na ordem de `Equipe::equipamentos`.
    pub horas_eq: Vec<f64>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Equipe {
    pub funcoes: Vec<String>,
    pub equipamentos: Vec<String>,
    pub linhas: Vec<LinhaEquipe>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Resumo {
    pub custos: Custos,
    pub direto: f64,
    pub cif: f64,
    pub contingencia: f64,
    pub total: f64,
    pub nao_recorrente: f64,
    pub custo_lote: f64,
    pub preco: f64,
    pub lucro: f64,
    pub hh: f64,
    pub hm: f64,
    pub prazo_du: i64,
    pub data_fim: Option<NaiveDate>,
    pub pico_pessoas: i64,
    pub peso_total: f64,
    pub custo_por_kg: f64,
    pub n_etapas: usize,
    pub n_subs: usize,
    pub n_servicos: usize,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Semana {
    pub inicio: NaiveDate,
    pub custos: Custos,
    pub total: f64,
    pub acumulado: f64,
    pub acumulado_por_natureza: Custos,
    pub hh: f64,
}

/// Uso de uma função de mão de obra por semana.
#[derive(Debug, Clone, Default, Serialize)]
pub struct UsoRecurso {
    pub codigo: String,
    /// Pessoas cadastradas com essa função (0 = capacidade desconhecida).
    pub pessoas: usize,
    /// HH necessárias por semana (mesma ordem de `Resultado::semanas`).
    pub demanda: Vec<f64>,
    /// HH disponíveis por semana (pessoas × dias úteis × horas por dia).
    pub capacidade: Vec<f64>,
    /// Semanas em que a demanda passa da capacidade.
    pub semanas_superalocadas: usize,
    /// Maior ocupação (demanda ÷ capacidade) do projeto.
    pub pico_ocupacao: f64,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Resultado {
    pub composicoes: Vec<CalcComp>,
    pub servicos: Vec<CalcServ>,
    pub eap: Vec<CalcEap>,
    pub materiais: Vec<CalcInsumo>,
    pub consumiveis: Vec<CalcInsumo>,
    pub mao_obra: Vec<CalcInsumo>,
    pub equipamentos: Vec<CalcInsumo>,
    pub terceiros: Vec<CalcInsumo>,
    pub equipe: Equipe,
    pub resumo: Resumo,
    pub semanas: Vec<Semana>,
    /// Demanda x capacidade semanal de cada função (superalocação).
    pub uso_recursos: Vec<UsoRecurso>,
    pub avisos: Vec<String>,
    /// Tarefas, pendências, ferramentas, pessoas e planejado x realizado (ver [`crate::execucao`]).
    pub execucao: crate::execucao::Execucao,
}

// ---------------------------------------------------------------------------------------------
// Preços efetivos
// ---------------------------------------------------------------------------------------------

/// Custo-hora de uma função: CLT = salário × (1 + encargos) ÷ horas pagas; PJ = valor-hora.
pub fn custo_hora_mo(m: &MaoObra, cfg: &Config) -> f64 {
    if m.regime.trim().eq_ignore_ascii_case("CLT") {
        if cfg.horas_mes > 0.0 {
            m.valor * (1.0 + cfg.encargos) / cfg.horas_mes
        } else {
            0.0
        }
    } else {
        m.valor
    }
}

/// Custo-hora de um equipamento: valor digitado (locação/fixo) ou depreciação + manutenção + energia.
pub fn custo_hora_eq(e: &Equipamento, cfg: &Config) -> f64 {
    if e.valor_hora > 0.0 {
        return e.valor_hora;
    }
    let depreciacao = if e.vida_h > 0.0 { e.aquisicao * (1.0 - e.residual) / e.vida_h } else { 0.0 };
    depreciacao * (1.0 + e.manut) + e.kw * e.fator * cfg.p_kwh
}

/// Dados de um insumo do cadastro, como a composição precisa enxergar.
struct InfoInsumo {
    descricao: String,
    un: String,
    preco: f64,
}

fn cadastro(p: &Projeto) -> HashMap<(Tipo, String), InfoInsumo> {
    let mut m = HashMap::new();
    for x in &p.materiais {
        m.insert((Tipo::Material, x.codigo.clone()),
                 InfoInsumo { descricao: x.descricao.clone(), un: x.un.clone(), preco: x.preco });
    }
    for x in &p.consumiveis {
        m.insert((Tipo::Consumivel, x.codigo.clone()),
                 InfoInsumo { descricao: x.descricao.clone(), un: x.un.clone(), preco: x.preco });
    }
    for x in &p.mao_obra {
        m.insert((Tipo::MaoObra, x.codigo.clone()),
                 InfoInsumo { descricao: x.funcao.clone(), un: "h".into(), preco: custo_hora_mo(x, &p.config) });
    }
    for x in &p.equipamentos {
        m.insert((Tipo::Equipamento, x.codigo.clone()),
                 InfoInsumo { descricao: x.nome.clone(), un: "h".into(), preco: custo_hora_eq(x, &p.config) });
    }
    for x in &p.terceiros {
        m.insert((Tipo::Terceiro, x.codigo.clone()),
                 InfoInsumo { descricao: x.servico.clone(), un: x.un.clone(), preco: x.preco });
    }
    m
}

// ---------------------------------------------------------------------------------------------
// Cálculo principal
// ---------------------------------------------------------------------------------------------

/// Calcula o projeto inteiro. `hoje` define a situação das compras ("Pedir já", "Atrasado").
pub fn calcular(p: &Projeto, hoje: NaiveDate) -> Resultado {
    let cfg = &p.config;
    let mut avisos = Vec::new();
    let (ctx, av) = Contexto::novo(&p.parametros);
    avisos.extend(av);
    let cal = calendario_do_projeto(p);
    let cad = cadastro(p);

    // ---- serviços: quantidade e etapa ----
    let mut serv_idx: HashMap<&str, usize> = HashMap::new();
    let mut servicos: Vec<CalcServ> = p.servicos.iter().enumerate().map(|(i, s)| {
        let cod = s.codigo.trim();
        if !cod.is_empty() && serv_idx.insert(cod, i).is_some() {
            avisos.push(format!("Serviço {cod} está duplicado"));
        }
        CalcServ {
            id: s.id,
            etapa: etapa_de(s.sub.trim()).to_string(),
            qtd: ctx.avaliar_ou_zero(&s.qtd, &format!("Serviço {cod} (quantidade)"), &mut avisos),
            ok: true,
            ..Default::default()
        }
    }).collect();

    // ---- composições ----
    let mut comps = Vec::with_capacity(p.composicoes.len());
    // consumo por insumo: (tipo, código) -> (qtd, valor, data mais cedo em que é necessário)
    let mut consumo: HashMap<(Tipo, String), (f64, f64)> = HashMap::new();
    // HH e horas-máquina por (código da EAP, código do insumo)
    let mut horas_por_eap: HashMap<(String, Tipo, String), f64> = HashMap::new();
    for c in &p.composicoes {
        let sc = c.servico.trim();
        let mut cc = CalcComp { id: c.id, ok: true, ..Default::default() };
        let si = serv_idx.get(sc).copied();
        if si.is_none() && !sc.is_empty() {
            cc.ok = false;
            avisos.push(format!("Composição: serviço {sc} não existe"));
        }
        match cad.get(&(c.tipo, c.insumo.trim().to_string())) {
            Some(info) => {
                cc.descricao = info.descricao.clone();
                cc.un = info.un.clone();
                cc.preco = info.preco;
            }
            None => {
                if !c.insumo.trim().is_empty() {
                    cc.ok = false;
                    cc.descricao = "⚠ código não cadastrado neste tipo".into();
                    avisos.push(format!("Composição do serviço {sc}: {} {} não cadastrado",
                                        c.tipo.nome(), c.insumo));
                }
            }
        }
        cc.coef = ctx.avaliar_ou_zero(&c.coef, &format!("Composição do serviço {sc} (coeficiente)"), &mut avisos);
        if let Some(i) = si {
            let s = &p.servicos[i];
            cc.qtd_servico = servicos[i].qtd;
            cc.sub = s.sub.trim().to_string();
            cc.etapa = etapa_de(&cc.sub).to_string();
        }
        cc.qtd_total = cc.coef * cc.qtd_servico;
        cc.total = cc.qtd_total * cc.preco;
        if let Some(i) = si {
            servicos[i].custos.somar_tipo(c.tipo, cc.total);
            match c.tipo {
                Tipo::MaoObra => servicos[i].hh += cc.qtd_total,
                Tipo::Equipamento => servicos[i].hm += cc.qtd_total,
                _ => {}
            }
        }
        if !c.insumo.trim().is_empty() {
            let e = consumo.entry((c.tipo, c.insumo.trim().to_string())).or_default();
            e.0 += cc.qtd_total;
            e.1 += cc.total;
            if matches!(c.tipo, Tipo::MaoObra | Tipo::Equipamento) && !cc.sub.is_empty() {
                for chave in chaves_eap(&cc.sub) {
                    *horas_por_eap.entry((chave, c.tipo, c.insumo.trim().to_string())).or_default() += cc.qtd_total;
                }
            }
        }
        comps.push(cc);
    }

    // ---- totais dos serviços (+ lançamentos diretos) ----
    for (s, cs) in p.servicos.iter().zip(servicos.iter_mut()) {
        cs.custos.mat += s.direto_mat;
        cs.custos.con += s.direto_con;
        cs.custos.mo += s.direto_mo;
        cs.custos.eq += s.direto_eq;
        cs.custos.ter += s.direto_ter;
        cs.total = cs.custos.total();
        cs.unitario = if cs.qtd != 0.0 { cs.total / cs.qtd } else { 0.0 };
    }

    // ---- cronograma ----
    let andamento = andamento_da_eap(p, &servicos);
    let mut prog = crate::cronograma::programar_com(&p.eap, &cal, cfg.data_inicio, &andamento, Some(hoje));
    let codigos_eap: HashSet<&str> = p.eap.iter().map(|e| e.codigo.trim()).filter(|c| !c.is_empty()).collect();
    for (i, it) in p.eap.iter().enumerate() {
        let c = it.codigo.trim();
        if eh_sub(c) && !codigos_eap.contains(etapa_de(c)) {
            prog[i].avisos.push(format!("Cadastre a etapa {} na EAP", etapa_de(c)));
        }
    }
    for (s, cs) in p.servicos.iter().zip(servicos.iter_mut()) {
        if !s.codigo.trim().is_empty() && !codigos_eap.contains(s.sub.trim()) {
            cs.ok = false;
            avisos.push(format!("Serviço {}: sub-etapa \"{}\" não existe na EAP", s.codigo, s.sub));
        }
    }

    // ---- custos, HH e horas-máquina por linha da EAP ----
    let mut por_eap: HashMap<String, (Custos, f64, f64)> = HashMap::new();
    for (s, cs) in p.servicos.iter().zip(servicos.iter()) {
        for chave in chaves_eap(s.sub.trim()) {
            let e = por_eap.entry(chave).or_default();
            e.0.somar(&cs.custos);
            e.1 += cs.hh;
            e.2 += cs.hm;
        }
    }
    let direto: f64 = servicos.iter().map(|s| s.total).sum();
    let funcoes: Vec<String> = p.mao_obra.iter().map(|m| m.codigo.trim().to_string()).collect();
    let equips: Vec<String> = p.equipamentos.iter().map(|m| m.codigo.trim().to_string()).collect();
    let mut eap_calc = Vec::with_capacity(p.eap.len());
    let mut linhas_equipe = Vec::with_capacity(p.eap.len());
    for (i, it) in p.eap.iter().enumerate() {
        let c = it.codigo.trim().to_string();
        let (custos, hh, hm) = por_eap.get(&c).copied().unwrap_or_default();
        let pr = &mut prog[i];
        let (ini, fim) = (pr.ini, pr.fim);
        let du = if pr.marco { 0 } else { (pr.f - pr.s).max(0) };
        let total = custos.total();
        // equipe: pessoas = arredondar para cima (HH ÷ (dias úteis × h/dia))
        let hh_f: Vec<f64> = funcoes.iter()
            .map(|f| horas_por_eap.get(&(c.clone(), Tipo::MaoObra, f.clone())).copied().unwrap_or(0.0)).collect();
        let pessoas: Vec<i64> = hh_f.iter().map(|&h| {
            if h <= 1e-9 { 0 } else { (h / (du.max(1) as f64 * cfg.horas_dia.max(0.1)) - 1e-9).ceil() as i64 }
        }).collect();
        let total_pessoas = pessoas.iter().sum();
        let horas_eq = equips.iter()
            .map(|f| horas_por_eap.get(&(c.clone(), Tipo::Equipamento, f.clone())).copied().unwrap_or(0.0)).collect();
        linhas_equipe.push(LinhaEquipe { id: it.id, hh: hh_f, pessoas, total_pessoas, horas_eq });
        eap_calc.push(CalcEap {
            id: it.id,
            sub: eh_sub(&c),
            etapa: etapa_de(&c).to_string(),
            ini, fim, dias_uteis: du,
            custos, total,
            pct: if direto > 0.0 && !eh_sub(&c) { total / direto } else { 0.0 },
            hh, hm,
            pessoas: total_pessoas,
            avisos: std::mem::take(&mut pr.avisos),
            ini_tarde: pr.ini_tarde,
            fim_tarde: pr.fim_tarde,
            folga_total: pr.folga_total,
            folga_livre: pr.folga_livre,
            critico: pr.critico,
            marco: pr.marco,
            concluido: concluido_da_linha(p, &servicos, &c),
            s: pr.s,
            f: pr.f,
        });
    }

    // ---- consumo por insumo, datas de compra ----
    let ini_eap: HashMap<&str, NaiveDate> = p.eap.iter().zip(eap_calc.iter())
        .filter_map(|(it, c)| c.ini.map(|d| (it.codigo.trim(), d))).collect();
    // data mais cedo em que cada insumo é usado (início da sub-etapa do serviço)
    let mut necessario: HashMap<(Tipo, String), NaiveDate> = HashMap::new();
    for (c, cc) in p.composicoes.iter().zip(comps.iter()) {
        if cc.qtd_total <= 0.0 {
            continue;
        }
        if let Some(&d) = ini_eap.get(cc.sub.as_str()) {
            let e = necessario.entry((c.tipo, c.insumo.trim().to_string())).or_insert(d);
            if d < *e {
                *e = d;
            }
        }
    }
    let insumo = |t: Tipo, id: i64, cod: &str, custo_unit: f64, peso: f64, lead: Option<i64>| -> CalcInsumo {
        let chave = (t, cod.trim().to_string());
        let (qtd, valor) = consumo.get(&chave).copied().unwrap_or_default();
        let nec = if qtd > 0.0 { necessario.get(&chave).copied() } else { None };
        let pedir = match (nec, lead) { (Some(d), Some(l)) => Some(cal.dia_util(d, -l.max(0))), _ => None };
        let situacao = match pedir {
            Some(d) if d < hoje => "Atrasado",
            Some(d) if (d - hoje).num_days() <= 10 => "Pedir já",
            Some(_) => "OK",
            None => "",
        }.to_string();
        CalcInsumo { id, codigo: cod.to_string(), custo_unit, qtd, valor, peso_total: qtd * peso, necessario: nec,
                     pedir_ate: pedir, situacao }
    };
    let materiais: Vec<CalcInsumo> = p.materiais.iter().map(|m| {
        let peso = if m.un.trim().eq_ignore_ascii_case("kg") { 1.0 } else { m.peso_unit };
        insumo(Tipo::Material, m.id, &m.codigo, m.preco, peso, Some(m.lead))
    }).collect();
    let consumiveis = p.consumiveis.iter()
        .map(|m| insumo(Tipo::Consumivel, m.id, &m.codigo, m.preco, 0.0, None)).collect();
    let mao_obra = p.mao_obra.iter()
        .map(|m| insumo(Tipo::MaoObra, m.id, &m.codigo, custo_hora_mo(m, cfg), 0.0, None)).collect();
    let equipamentos = p.equipamentos.iter()
        .map(|m| insumo(Tipo::Equipamento, m.id, &m.codigo, custo_hora_eq(m, cfg), 0.0, None)).collect();
    let terceiros = p.terceiros.iter()
        .map(|m| insumo(Tipo::Terceiro, m.id, &m.codigo, m.preco, 0.0, Some(m.lead))).collect();

    // ---- resumo ----
    let mut custos = Custos::default();
    for s in &servicos {
        custos.somar(&s.custos);
    }
    let cif = custos.mo * cfg.cif_pct;
    let contingencia = direto * cfg.conting;
    let total = direto + cif + contingencia;
    let nao_recorrente: f64 = p.servicos.iter().zip(servicos.iter())
        .filter(|(s, _)| s.nao_recorrente).map(|(_, c)| c.total).sum();
    let lote = cfg.n_lote.max(1.0);
    let custo_lote = total - nao_recorrente * (1.0 + cfg.conting) * (1.0 - 1.0 / lote);
    let divisor = 1.0 - cfg.impostos - cfg.margem;
    let preco = if divisor > 0.0 { custo_lote / divisor } else { 0.0 };
    if divisor <= 0.0 {
        avisos.push("Impostos + margem somam 100% ou mais: preço não pode ser calculado".into());
    }
    let data_fim = eap_calc.iter().filter_map(|e| e.fim).max();
    let peso_total: f64 = materiais.iter().map(|m| m.peso_total).sum();
    let resumo = Resumo {
        custos,
        direto,
        cif,
        contingencia,
        total,
        nao_recorrente,
        custo_lote,
        preco,
        lucro: preco * cfg.margem,
        hh: servicos.iter().map(|s| s.hh).sum(),
        hm: servicos.iter().map(|s| s.hm).sum(),
        prazo_du: data_fim.map(|f| cal.dias_uteis(cfg.data_inicio, f)).unwrap_or(0),
        data_fim,
        pico_pessoas: eap_calc.iter().map(|e| e.pessoas).max().unwrap_or(0),
        peso_total,
        custo_por_kg: if peso_total > 0.0 { total / peso_total } else { 0.0 },
        n_etapas: p.eap.iter().filter(|e| !e.codigo.trim().is_empty() && !eh_sub(&e.codigo)).count(),
        n_subs: p.eap.iter().filter(|e| eh_sub(&e.codigo)).count(),
        n_servicos: p.servicos.iter().filter(|s| !s.codigo.trim().is_empty()).count(),
    };

    // ---- distribuição semanal (só linhas folha: sub-etapas e etapas sem sub-etapas) ----
    let semanas = distribuir_semanas(p, &eap_calc, &cal, cfg.data_inicio, data_fim);
    let uso_recursos = uso_de_recursos(p, &eap_calc, &linhas_equipe, &funcoes, &cal, &semanas);

    let mut res = Resultado {
        composicoes: comps,
        servicos,
        eap: eap_calc,
        materiais,
        consumiveis,
        mao_obra,
        equipamentos,
        terceiros,
        equipe: Equipe { funcoes, equipamentos: equips, linhas: linhas_equipe },
        resumo,
        semanas,
        uso_recursos,
        avisos,
        execucao: Default::default(),
    };
    // a execução usa as datas e custos já calculados acima
    res.execucao = crate::execucao::calcular(p, &res, &cal, hoje);
    res
}

/// Códigos da EAP que recebem os valores de uma sub-etapa: ela mesma e a sua etapa
/// (uma vez só quando o serviço está ligado direto à etapa).
fn chaves_eap(sub: &str) -> Vec<String> {
    let e = etapa_de(sub);
    if e == sub { vec![sub.to_string()] } else { vec![sub.to_string(), e.to_string()] }
}

/// Demanda semanal de HH de cada função (rateada pelos dias úteis das linhas folha) e a capacidade
/// das pessoas cadastradas com essa função.
fn uso_de_recursos(p: &Projeto, eap: &[CalcEap], equipe: &[LinhaEquipe], funcoes: &[String], cal: &Calendario,
                   semanas: &[Semana]) -> Vec<UsoRecurso> {
    let tem_sub: HashSet<&str> = p.eap.iter().filter(|e| eh_sub(&e.codigo)).map(|e| etapa_de(&e.codigo)).collect();
    let folha = |it: &ItemEap| !it.codigo.trim().is_empty() && (eh_sub(&it.codigo) || !tem_sub.contains(it.codigo.trim()));
    funcoes.iter().enumerate().map(|(k, f)| {
        let pessoas = p.pessoas.iter().filter(|pe| pe.funcao.trim() == f).count();
        let mut demanda = vec![0.0; semanas.len()];
        let mut capacidade = vec![0.0; semanas.len()];
        for (w, sem) in semanas.iter().enumerate() {
            let sexta_ou_dom = sem.inicio + chrono::Duration::days(6);
            capacidade[w] = pessoas as f64 * cal.dias_uteis(sem.inicio, sexta_ou_dom) as f64 * p.config.horas_dia;
            for ((it, c), q) in p.eap.iter().zip(eap.iter()).zip(equipe.iter()) {
                let hh = q.hh.get(k).copied().unwrap_or(0.0);
                if hh <= 0.0 || !folha(it) {
                    continue;
                }
                let (Some(a), Some(b)) = (c.ini, c.fim) else { continue };
                if a > sexta_ou_dom || b < sem.inicio {
                    continue;
                }
                let dentro = cal.dias_uteis(a.max(sem.inicio), b.min(sexta_ou_dom)) as f64;
                demanda[w] += hh * dentro / (c.dias_uteis.max(1) as f64);
            }
        }
        let superalocadas = demanda.iter().zip(capacidade.iter()).filter(|(d, c)| **c > 0.0 && **d > **c + 1e-6).count();
        let pico = demanda.iter().zip(capacidade.iter()).filter(|(_, c)| **c > 0.0)
            .map(|(d, c)| d / c).fold(0.0, f64::max);
        UsoRecurso { codigo: f.clone(), pessoas, demanda, capacidade, semanas_superalocadas: superalocadas, pico_ocupacao: pico }
    }).collect()
}

fn distribuir_semanas(p: &Projeto, eap: &[CalcEap], cal: &Calendario, inicio: NaiveDate,
                      fim: Option<NaiveDate>) -> Vec<Semana> {
    let Some(fim) = fim else { return Vec::new() };
    let tem_sub: HashSet<&str> = p.eap.iter().filter(|e| eh_sub(&e.codigo)).map(|e| etapa_de(&e.codigo)).collect();
    let folhas: Vec<&CalcEap> = p.eap.iter().zip(eap.iter())
        .filter(|(it, c)| c.ini.is_some() && (eh_sub(&it.codigo) || !tem_sub.contains(it.codigo.trim())))
        .map(|(_, c)| c).collect();
    let mut semanas = Vec::new();
    let mut s = segunda(inicio);
    let ultima = segunda(fim);
    let mut acum = 0.0;
    let mut acum_nat = Custos::default();
    while s <= ultima && semanas.len() < 520 {
        let sexta = s + chrono::Duration::days(6); // semana inteira (o calendário pode ter sábado ou domingo)
        let mut sem = Semana { inicio: s, ..Default::default() };
        for f in &folhas {
            let (a, b) = (f.ini.unwrap(), f.fim.unwrap());
            if a > sexta || b < s {
                continue;
            }
            let dentro = cal.dias_uteis(a.max(s), b.min(sexta)) as f64;
            let frac = dentro / (f.dias_uteis.max(1) as f64);
            sem.custos.somar(&f.custos.escalar(frac));
            sem.hh += f.hh * frac;
        }
        sem.total = sem.custos.total();
        acum += sem.total;
        acum_nat.somar(&sem.custos);
        sem.acumulado = acum;
        sem.acumulado_por_natureza = acum_nat;
        semanas.push(sem);
        s += chrono::Duration::days(7);
    }
    semanas
}

/// Calendário do projeto: dias da semana trabalhados, feriados (folgas) e exceções trabalhadas.
pub fn calendario_do_projeto(p: &Projeto) -> Calendario {
    Calendario::novo(p.feriados.iter().filter(|f| !f.trabalha).map(|f| f.data))
        .com_semana(&p.config.dias_semana)
        .com_extras(p.feriados.iter().filter(|f| f.trabalha).map(|f| f.data))
}

/// % concluído de uma linha da EAP a partir dos serviços (ponderado pelo custo; sem custo, pela contagem).
/// Andamento real de cada linha da EAP a partir dos serviços dela (para o cronograma):
/// início real = o mais cedo; término real só quando todos os serviços estão concluídos com data.
pub fn andamento_da_eap(p: &Projeto, servicos: &[CalcServ]) -> Vec<crate::cronograma::Andamento> {
    p.eap.iter().map(|e| {
        let codigo = e.codigo.trim();
        let dela: Vec<&Servico> = p.servicos.iter().filter(|s| {
            let sub = s.sub.trim();
            !codigo.is_empty() && (sub == codigo || (!eh_sub(codigo) && etapa_de(sub) == codigo))
        }).collect();
        let concluido = |s: &Servico| s.status == "Concluído" || s.pct >= 1.0;
        let inicio_real = dela.iter().filter_map(|s| s.inicio_real.or(if concluido(s) { s.fim_real } else { None })).min();
        let fim_real = if !dela.is_empty() && dela.iter().all(|s| concluido(s) && s.fim_real.is_some()) {
            dela.iter().filter_map(|s| s.fim_real).max()
        } else {
            None
        };
        crate::cronograma::Andamento { inicio_real, fim_real, pct: concluido_da_linha(p, servicos, codigo) }
    }).collect()
}

fn concluido_da_linha(p: &Projeto, calc: &[CalcServ], codigo: &str) -> f64 {
    let (mut peso, mut feito, mut n, mut soma) = (0.0, 0.0, 0.0, 0.0);
    for (s, c) in p.servicos.iter().zip(calc.iter()) {
        let sub = s.sub.trim();
        if sub == codigo || (!eh_sub(codigo) && etapa_de(sub) == codigo) {
            let pct = if s.status == "Concluído" { 1.0 } else { s.pct.clamp(0.0, 1.0) };
            peso += c.total;
            feito += c.total * pct;
            n += 1.0;
            soma += pct;
        }
    }
    if peso > 0.0 { feito / peso } else if n > 0.0 { soma / n } else { 0.0 }
}
