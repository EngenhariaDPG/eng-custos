//! Troca de cronogramas com o MS Project (e o Eng Project, ProjectLibre etc.) pelo formato XML
//! oficial do MS Project (MSPDI — "Microsoft Project XML").
//!
//! **Exportar:** etapas viram tarefas-resumo (nível 1) e sub-etapas viram tarefas (nível 2), com
//! duração, vínculos (TI/II/TT/IT com atraso), restrições, data-limite, % concluído, custo e linha de base.
//! As funções de mão de obra viram recursos (com custo-hora) e as HH de cada função em cada sub-etapa
//! viram atribuições. O calendário (dias da semana e feriados) vai junto.
//!
//! **Importar:** cria um projeto novo. Tarefas de nível 1 viram etapas; tarefas que não são resumo, em
//! qualquer nível abaixo, viram sub-etapas da sua etapa (resumos intermediários entram no nome). Cada
//! sub-etapa ganha um serviço "Execução" com as horas dos recursos atribuídos como composição de mão de obra.

use std::collections::HashMap;

use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime};
use serde::Deserialize;

use crate::calc::{calendario_do_projeto, custo_hora_mo, Resultado};
use crate::cronograma::{escrever_vinculos, vinculos_do_item, TipoVinculo, Vinculo};
use crate::modelo::*;

// =============================================================================================
// Exportação
// =============================================================================================

fn esc(t: &str) -> String {
    t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn dt(d: Option<NaiveDate>, hora: &str) -> String {
    d.map(|d| format!("{}T{hora}", d.format("%Y-%m-%d"))).unwrap_or_default()
}

/// Duração em horas no formato do MSPDI (PT40H0M0S).
fn duracao_xml(horas: f64) -> String {
    let h = horas.max(0.0);
    let hi = h.floor();
    let m = ((h - hi) * 60.0).round();
    format!("PT{}H{}M0S", hi as i64, m as i64)
}

/// Gera o XML do MS Project do projeto calculado.
pub fn exportar(p: &Projeto, r: &Resultado) -> String {
    let cfg = &p.config;
    let min_dia = (cfg.horas_dia * 60.0).round() as i64;
    let mut x = String::with_capacity(64 * 1024);
    x.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n");
    x.push_str("<Project xmlns=\"http://schemas.microsoft.com/project\">\n");
    x.push_str(&format!("  <SaveVersion>14</SaveVersion>\n  <Name>{}</Name>\n  <Title>{}</Title>\n",
                        esc(&cfg.nome), esc(&cfg.nome)));
    x.push_str("  <ScheduleFromStart>1</ScheduleFromStart>\n");
    x.push_str(&format!("  <StartDate>{}</StartDate>\n", dt(Some(cfg.data_inicio), "08:00:00")));
    x.push_str(&format!("  <FinishDate>{}</FinishDate>\n", dt(r.resumo.data_fim, "17:00:00")));
    x.push_str(&format!("  <CalendarUID>1</CalendarUID>\n  <DefaultStartTime>08:00:00</DefaultStartTime>\n\
                         \x20 <MinutesPerDay>{min_dia}</MinutesPerDay>\n  <MinutesPerWeek>{}</MinutesPerWeek>\n\
                         \x20 <DaysPerMonth>20</DaysPerMonth>\n  <CurrencySymbol>R$</CurrencySymbol>\n\
                         \x20 <CurrencyCode>BRL</CurrencyCode>\n  <DurationFormat>7</DurationFormat>\n\
                         \x20 <WorkFormat>2</WorkFormat>\n", min_dia * 5));

    // ---- calendário: dias da semana (1 = domingo no MSPDI) e exceções ----
    let semana: Vec<bool> = cfg.dias_semana.chars().map(|c| c == '1').collect();
    x.push_str("  <Calendars>\n    <Calendar>\n      <UID>1</UID>\n      <Name>Padrão</Name>\n\
                \x20     <IsBaseCalendar>1</IsBaseCalendar>\n      <WeekDays>\n");
    for tipo in 1..=7u32 {
        // 1 = domingo ... 7 = sábado; a máscara do projeto começa na segunda
        let idx = (tipo as usize + 5) % 7;
        let trabalha = semana.get(idx).copied().unwrap_or(idx < 5);
        x.push_str(&format!("        <WeekDay>\n          <DayType>{tipo}</DayType>\n          <DayWorking>{}</DayWorking>\n",
                            trabalha as u8));
        if trabalha {
            let fim_manha = "12:00:00";
            let tarde_fim = format!("{:02}:{:02}:00", 13 + ((cfg.horas_dia - 4.0).max(0.0) as i64),
                                    (((cfg.horas_dia - 4.0).max(0.0).fract()) * 60.0).round() as i64);
            x.push_str(&format!("          <WorkingTimes>\n            <WorkingTime><FromTime>08:00:00</FromTime><ToTime>{fim_manha}</ToTime></WorkingTime>\n\
                                 \x20           <WorkingTime><FromTime>13:00:00</FromTime><ToTime>{tarde_fim}</ToTime></WorkingTime>\n\
                                 \x20         </WorkingTimes>\n"));
        }
        x.push_str("        </WeekDay>\n");
    }
    for f in &p.feriados {
        x.push_str(&format!("        <WeekDay>\n          <DayType>0</DayType>\n          <DayWorking>{}</DayWorking>\n\
                             \x20         <TimePeriod><FromDate>{}</FromDate><ToDate>{}</ToDate></TimePeriod>\n",
                            f.trabalha as u8, dt(Some(f.data), "00:00:00"), dt(Some(f.data), "23:59:00")));
        if f.trabalha {
            x.push_str("          <WorkingTimes><WorkingTime><FromTime>08:00:00</FromTime><ToTime>17:00:00</ToTime></WorkingTime></WorkingTimes>\n");
        }
        x.push_str("        </WeekDay>\n");
    }
    x.push_str("      </WeekDays>\n    </Calendar>\n  </Calendars>\n");

    // ---- tarefas ----
    let uid: HashMap<&str, usize> = p.eap.iter().enumerate()
        .filter(|(_, e)| !e.codigo.trim().is_empty()).map(|(i, e)| (e.codigo.trim(), i + 1)).collect();
    let tem_sub: std::collections::HashSet<&str> = p.eap.iter().filter(|e| eh_sub(&e.codigo))
        .map(|e| etapa_de(&e.codigo)).collect();
    let base: HashMap<&str, &LinhaBase> = p.linha_base.iter().filter(|b| b.nivel == "EAP")
        .map(|b| (b.codigo.trim(), b)).collect();
    x.push_str("  <Tasks>\n");
    // tarefa 0 = resumo do projeto
    x.push_str(&format!("    <Task>\n      <UID>0</UID>\n      <ID>0</ID>\n      <Name>{}</Name>\n      <OutlineLevel>0</OutlineLevel>\n\
                         \x20     <Summary>1</Summary>\n      <Start>{}</Start>\n      <Finish>{}</Finish>\n    </Task>\n",
                        esc(&cfg.nome), dt(Some(cfg.data_inicio), "08:00:00"), dt(r.resumo.data_fim, "17:00:00")));
    let andamento = crate::calc::andamento_da_eap(p, &r.servicos);
    let mut num_etapa = 0;
    let mut num_sub = 0;
    for (i, (e, c)) in p.eap.iter().zip(r.eap.iter()).enumerate() {
        let codigo = e.codigo.trim();
        if codigo.is_empty() {
            continue;
        }
        let sub = eh_sub(codigo);
        if sub { num_sub += 1; } else { num_etapa += 1; num_sub = 0; }
        let resumo = !sub && tem_sub.contains(codigo);
        let dias = if c.marco { 0 } else { (c.f - c.s).max(0) };
        let horas = dias as f64 * cfg.horas_dia;
        let (tipo_r, data_r) = match e.restricao.as_str() {
            "Não iniciar antes de" => (4, e.restricao_data),
            "Iniciar em" => (2, e.restricao_data),
            "Terminar em" => (3, e.restricao_data),
            "Não terminar depois de" => (7, e.restricao_data),
            _ => (0, None),
        };
        x.push_str("    <Task>\n");
        x.push_str(&format!("      <UID>{}</UID>\n      <ID>{}</ID>\n      <Name>{}</Name>\n      <WBS>{}</WBS>\n",
                            i + 1, i + 1, esc(&e.descricao), esc(codigo)));
        x.push_str(&format!("      <OutlineNumber>{}</OutlineNumber>\n      <OutlineLevel>{}</OutlineLevel>\n",
                            if sub { format!("{num_etapa}.{num_sub}") } else { num_etapa.to_string() }, if sub { 2 } else { 1 }));
        x.push_str(&format!("      <Summary>{}</Summary>\n      <Milestone>{}</Milestone>\n      <Critical>{}</Critical>\n",
                            resumo as u8, c.marco as u8, c.critico as u8));
        x.push_str(&format!("      <Start>{}</Start>\n      <Finish>{}</Finish>\n", dt(c.ini, "08:00:00"), dt(c.fim, "17:00:00")));
        x.push_str(&format!("      <Duration>{}</Duration>\n      <DurationFormat>7</DurationFormat>\n", duracao_xml(horas)));
        x.push_str(&format!("      <Work>{}</Work>\n", duracao_xml(c.hh)));
        x.push_str(&format!("      <PercentComplete>{}</PercentComplete>\n", (c.concluido * 100.0).round() as i64));
        x.push_str(&format!("      <Cost>{:.2}</Cost>\n      <FixedCost>{:.2}</FixedCost>\n",
                            c.total, if resumo { 0.0 } else { c.custos.mat + c.custos.con + c.custos.eq + c.custos.ter }));
        x.push_str(&format!("      <TotalSlack>{}</TotalSlack>\n      <FreeSlack>{}</FreeSlack>\n",
                            c.folga_total * (cfg.horas_dia * 600.0) as i64, c.folga_livre * (cfg.horas_dia * 600.0) as i64));
        x.push_str(&format!("      <ConstraintType>{tipo_r}</ConstraintType>\n"));
        if let Some(d) = data_r {
            x.push_str(&format!("      <ConstraintDate>{}</ConstraintDate>\n", dt(Some(d), "08:00:00")));
        }
        if let Some(d) = e.data_limite {
            x.push_str(&format!("      <Deadline>{}</Deadline>\n", dt(Some(d), "17:00:00")));
        }
        x.push_str(&format!("      <Manual>{}</Manual>\n", (e.manual && !resumo) as u8));
        if e.atraso_nivel > 0 {
            // atraso de nivelamento em décimos de minuto, formato 7 (dias)
            x.push_str(&format!("      <LevelingDelay>{}</LevelingDelay>\n      <LevelingDelayFormat>7</LevelingDelayFormat>\n",
                                (e.atraso_nivel as f64 * cfg.horas_dia * 600.0).round() as i64));
        }
        if let (Some(a), true) = (andamento[i].inicio_real, !resumo) {
            x.push_str(&format!("      <ActualStart>{}</ActualStart>\n", dt(Some(a), "08:00:00")));
        }
        if let (Some(a), true) = (andamento[i].fim_real, !resumo) {
            x.push_str(&format!("      <ActualFinish>{}</ActualFinish>\n", dt(Some(a), "17:00:00")));
        }
        for v in vinculos_do_item(e) {
            let Some(&pu) = uid.get(v.codigo.as_str()) else { continue };
            let tipo = match v.tipo { TipoVinculo::TT => 0, TipoVinculo::TI => 1, TipoVinculo::IT => 2, TipoVinculo::II => 3 };
            // atraso em décimos de minuto
            let lag = (v.lag as f64 * cfg.horas_dia * 600.0).round() as i64;
            x.push_str(&format!("      <PredecessorLink>\n        <PredecessorUID>{pu}</PredecessorUID>\n        <Type>{tipo}</Type>\n\
                                 \x20       <LinkLag>{lag}</LinkLag>\n        <LagFormat>7</LagFormat>\n      </PredecessorLink>\n"));
        }
        if let Some(b) = base.get(codigo) {
            x.push_str(&format!("      <Baseline>\n        <Number>0</Number>\n        <Start>{}</Start>\n        <Finish>{}</Finish>\n\
                                 \x20       <Cost>{:.2}</Cost>\n        <Work>{}</Work>\n      </Baseline>\n",
                                dt(b.ini, "08:00:00"), dt(b.fim, "17:00:00"), b.custo, duracao_xml(b.hh)));
        }
        x.push_str("    </Task>\n");
    }
    x.push_str("  </Tasks>\n");

    // ---- recursos (funções de mão de obra) ----
    x.push_str("  <Resources>\n");
    for (k, m) in p.mao_obra.iter().enumerate() {
        let pessoas = p.pessoas.iter().filter(|pe| pe.funcao.trim() == m.codigo.trim()).count().max(1);
        x.push_str(&format!("    <Resource>\n      <UID>{}</UID>\n      <ID>{}</ID>\n      <Name>{}</Name>\n      <Initials>{}</Initials>\n\
                             \x20     <Type>1</Type>\n      <MaxUnits>{:.2}</MaxUnits>\n      <StandardRate>{:.2}</StandardRate>\n\
                             \x20     <StandardRateFormat>2</StandardRateFormat>\n      <CalendarUID>1</CalendarUID>\n    </Resource>\n",
                            k + 1, k + 1, esc(&m.funcao), esc(&m.codigo), pessoas as f64, custo_hora_mo(m, cfg)));
    }
    x.push_str("  </Resources>\n");

    // ---- atribuições: HH de cada função em cada linha folha ----
    x.push_str("  <Assignments>\n");
    let mut au = 1;
    for (i, ((e, c), q)) in p.eap.iter().zip(r.eap.iter()).zip(r.equipe.linhas.iter()).enumerate() {
        if e.codigo.trim().is_empty() || (!eh_sub(&e.codigo) && tem_sub.contains(e.codigo.trim())) {
            continue;
        }
        for (k, hh) in q.hh.iter().enumerate() {
            if *hh <= 0.0 {
                continue;
            }
            let unidades = hh / ((c.dias_uteis.max(1) as f64) * cfg.horas_dia);
            x.push_str(&format!("    <Assignment>\n      <UID>{au}</UID>\n      <TaskUID>{}</TaskUID>\n      <ResourceUID>{}</ResourceUID>\n\
                                 \x20     <Units>{:.2}</Units>\n      <Work>{}</Work>\n      <Start>{}</Start>\n      <Finish>{}</Finish>\n    </Assignment>\n",
                                i + 1, k + 1, unidades, duracao_xml(*hh), dt(c.ini, "08:00:00"), dt(c.fim, "17:00:00")));
            au += 1;
        }
    }
    x.push_str("  </Assignments>\n</Project>\n");
    x
}

// =============================================================================================
// Importação
// =============================================================================================

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
struct XProjeto {
    name: String,
    title: String,
    start_date: String,
    minutes_per_day: Option<f64>,
    calendars: XCalendars,
    tasks: XTasks,
    resources: XResources,
    assignments: XAssignments,
}
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct XCalendars {
    #[serde(rename = "Calendar")]
    lista: Vec<XCalendar>,
}
#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
struct XCalendar {
    #[serde(rename = "UID")]
    uid: i64,
    is_base_calendar: i64,
    week_days: XWeekDays,
    exceptions: XExceptions,
}
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct XWeekDays {
    #[serde(rename = "WeekDay")]
    lista: Vec<XWeekDay>,
}
#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
struct XWeekDay {
    day_type: i64,
    day_working: i64,
    time_period: Option<XPeriodo>,
}
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct XExceptions {
    #[serde(rename = "Exception")]
    lista: Vec<XException>,
}
#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
struct XException {
    time_period: Option<XPeriodo>,
    day_working: i64,
    name: String,
}
#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
struct XPeriodo {
    from_date: String,
    to_date: String,
}
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct XTasks {
    #[serde(rename = "Task")]
    lista: Vec<XTask>,
}
#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
struct XTask {
    #[serde(rename = "UID")]
    uid: i64,
    name: String,
    #[serde(rename = "WBS")]
    wbs: String,
    outline_level: i64,
    summary: i64,
    milestone: i64,
    duration: String,
    percent_complete: f64,
    constraint_type: i64,
    constraint_date: String,
    deadline: String,
    notes: String,
    manual: i64,
    start: String,
    leveling_delay: f64,
    actual_start: String,
    actual_finish: String,
    #[serde(rename = "PredecessorLink")]
    predecessoras: Vec<XLink>,
}
#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
struct XLink {
    #[serde(rename = "PredecessorUID")]
    predecessor_uid: i64,
    #[serde(rename = "Type")]
    tipo: Option<i64>,
    link_lag: f64,
    lag_format: i64,
}
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct XResources {
    #[serde(rename = "Resource")]
    lista: Vec<XResource>,
}
#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
struct XResource {
    #[serde(rename = "UID")]
    uid: i64,
    name: String,
    initials: String,
    #[serde(rename = "Type")]
    tipo: i64,
    standard_rate: f64,
}
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct XAssignments {
    #[serde(rename = "Assignment")]
    lista: Vec<XAssignment>,
}
#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
struct XAssignment {
    #[serde(rename = "TaskUID")]
    task_uid: i64,
    #[serde(rename = "ResourceUID")]
    resource_uid: i64,
    work: String,
}

#[derive(Debug, thiserror::Error)]
pub enum ErroMspdi {
    #[error("não foi possível ler o XML do MS Project: {0}")]
    Xml(String),
    #[error("o arquivo não tem tarefas")]
    SemTarefas,
}

/// Horas de uma duração MSPDI ("PT40H30M0S"); aceita também dias ("P5D").
fn horas_de(d: &str) -> f64 {
    let t = d.trim().trim_start_matches('P');
    let (dias, resto) = match t.split_once('T') { Some((a, b)) => (a, b), None => (t, "") };
    let num = |s: &str, sufixo: char| -> f64 {
        s.split_inclusive(|c: char| c.is_ascii_alphabetic())
            .find(|p| p.ends_with(sufixo)).and_then(|p| p.trim_end_matches(sufixo).parse::<f64>().ok()).unwrap_or(0.0)
    };
    num(dias, 'D') * 24.0 + num(resto, 'H') + num(resto, 'M') / 60.0 + num(resto, 'S') / 3600.0
}

fn data_de(s: &str) -> Option<NaiveDate> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S").map(|d| d.date())
        .or_else(|_| NaiveDate::parse_from_str(&s[..s.len().min(10)], "%Y-%m-%d")).ok()
}

/// Lê um XML do MS Project e monta um projeto novo (mantém premissas e cadastros de `base`).
pub fn importar(xml: &str, base: Projeto) -> Result<Projeto, ErroMspdi> {
    let x: XProjeto = quick_xml::de::from_str(xml).map_err(|e| ErroMspdi::Xml(e.to_string()))?;
    let mut p = base;
    p.eap.clear();
    p.servicos.clear();
    p.composicoes.clear();
    p.linha_base.clear();
    p.config.linha_base_em = None;
    let nome = if !x.title.trim().is_empty() { x.title.trim() } else { x.name.trim() };
    if !nome.is_empty() {
        p.config.nome = nome.trim_end_matches(".xml").to_string();
    }
    if let Some(d) = data_de(&x.start_date) {
        p.config.data_inicio = d;
    }
    let horas_dia = x.minutes_per_day.map(|m| m / 60.0).filter(|h| *h > 0.0).unwrap_or(8.0);
    p.config.horas_dia = horas_dia;

    // ---- calendário base ----
    if let Some(cal) = x.calendars.lista.iter().find(|c| c.is_base_calendar == 1).or(x.calendars.lista.first()) {
        let mut mascara: Vec<char> = p.config.dias_semana.chars().collect();
        if mascara.len() != 7 {
            mascara = "1111100".chars().collect();
        }
        let mut feriados = Vec::new();
        for w in &cal.week_days.lista {
            if (1..=7).contains(&w.day_type) {
                mascara[(w.day_type as usize + 5) % 7] = if w.day_working == 1 { '1' } else { '0' };
            } else if w.day_type == 0 {
                if let Some(tp) = &w.time_period {
                    feriados.push((tp.from_date.clone(), tp.to_date.clone(), w.day_working == 1, String::new()));
                }
            }
        }
        for e in &cal.exceptions.lista {
            if let Some(tp) = &e.time_period {
                feriados.push((tp.from_date.clone(), tp.to_date.clone(), e.day_working == 1, e.name.clone()));
            }
        }
        let _ = cal.uid;
        p.config.dias_semana = mascara.into_iter().collect();
        if !feriados.is_empty() {
            p.feriados.clear();
            let mut id = 1;
            for (a, b, trabalha, nome) in feriados {
                let (Some(a), Some(b)) = (data_de(&a), data_de(&b)) else { continue };
                let mut d = a;
                while d <= b && id < 2000 {
                    p.feriados.push(Feriado { id, data: d, descricao: if nome.is_empty() { "Exceção do calendário".into() } else { nome.clone() }, trabalha });
                    id += 1;
                    d += Duration::days(1);
                }
            }
        }
    }

    // ---- tarefas -> etapas e sub-etapas ----
    let tarefas: Vec<&XTask> = x.tasks.lista.iter().filter(|t| t.outline_level >= 1 && !t.name.trim().is_empty()).collect();
    if tarefas.is_empty() {
        return Err(ErroMspdi::SemTarefas);
    }
    // percorre em ordem montando o caminho de nomes dos resumos
    let mut cod_por_uid: HashMap<i64, String> = HashMap::new();
    let mut folhas_do_resumo: HashMap<i64, Vec<String>> = HashMap::new(); // resumo intermediário -> sub-etapas
    let mut pilha: Vec<(i64, i64, String)> = Vec::new(); // (nível, uid, nome) dos resumos abertos
    let (mut n_etapa, mut n_sub) = (0, 0);
    let mut etapa_atual = String::new();
    let mut id = 1;
    let mut info: Vec<(String, &XTask)> = Vec::new();
    for t in &tarefas {
        while pilha.last().is_some_and(|(nv, _, _)| *nv >= t.outline_level) {
            pilha.pop();
        }
        if t.outline_level == 1 {
            n_etapa += 1;
            n_sub = 0;
            etapa_atual = format!("E{:02}", n_etapa);
            cod_por_uid.insert(t.uid, etapa_atual.clone());
            p.eap.push(ItemEap { id, ordem: id, codigo: etapa_atual.clone(), descricao: t.name.trim().to_string(),
                                 ..Default::default() });
            info.push((etapa_atual.clone(), t));
            id += 1;
            if t.summary == 1 {
                pilha.push((1, t.uid, t.name.clone()));
            }
            continue;
        }
        if etapa_atual.is_empty() {
            // tarefa sem etapa de nível 1: cria uma etapa genérica
            n_etapa += 1;
            etapa_atual = format!("E{:02}", n_etapa);
            p.eap.push(ItemEap { id, ordem: id, codigo: etapa_atual.clone(), descricao: "Tarefas".into(), ..Default::default() });
            id += 1;
        }
        if t.summary == 1 {
            pilha.push((t.outline_level, t.uid, t.name.clone()));
            continue;
        }
        n_sub += 1;
        let codigo = format!("{etapa_atual}.{:02}", n_sub);
        // nome com os resumos intermediários: "Grupo › Tarefa"
        let caminho: Vec<String> = pilha.iter().filter(|(nv, _, _)| *nv >= 2).map(|(_, _, n)| n.trim().to_string()).collect();
        let nome = if caminho.is_empty() { t.name.trim().to_string() } else { format!("{} › {}", caminho.join(" › "), t.name.trim()) };
        for (_, uid, _) in pilha.iter().filter(|(nv, _, _)| *nv >= 2) {
            folhas_do_resumo.entry(*uid).or_default().push(codigo.clone());
        }
        cod_por_uid.insert(t.uid, codigo.clone());
        p.eap.push(ItemEap { id, ordem: id, codigo: codigo.clone(), descricao: nome, ..Default::default() });
        info.push((codigo, t));
        id += 1;
    }

    // ---- durações, vínculos, restrições ----
    for (codigo, t) in &info {
        let Some(it) = p.eap.iter_mut().find(|e| &e.codigo == codigo) else { continue };
        let dias = if t.milestone == 1 { 0.0 } else { horas_de(&t.duration) / horas_dia };
        it.duracao = if t.summary == 1 && t.outline_level == 1 { 0 } else { dias.round() as i64 };
        let mut vinc = Vec::new();
        for l in &t.predecessoras {
            let tipo = match l.tipo.unwrap_or(1) { 0 => TipoVinculo::TT, 2 => TipoVinculo::IT, 3 => TipoVinculo::II, _ => TipoVinculo::TI };
            // LinkLag em décimos de minuto; formatos de porcentagem (19/20) não são convertidos
            let lag = if matches!(l.lag_format, 19 | 20) { 0 } else { (l.link_lag / 600.0 / horas_dia).round() as i64 };
            let codigos = if let Some(c) = cod_por_uid.get(&l.predecessor_uid) {
                vec![c.clone()]
            } else {
                folhas_do_resumo.get(&l.predecessor_uid).cloned().unwrap_or_default()
            };
            for c in codigos {
                vinc.push(Vinculo { codigo: c, tipo, lag });
            }
        }
        it.predecessoras = escrever_vinculos(&vinc);
        let rd = data_de(&t.constraint_date);
        it.restricao = match t.constraint_type {
            4 if rd.is_some() => "Não iniciar antes de",
            2 if rd.is_some() => "Iniciar em",
            3 if rd.is_some() => "Terminar em",
            7 if rd.is_some() => "Não terminar depois de",
            _ => "",
        }.to_string();
        it.restricao_data = if it.restricao.is_empty() { None } else { rd };
        it.data_limite = data_de(&t.deadline);
        // tarefa manual: guarda a data de início digitada no MS Project
        if t.manual == 1 && t.summary == 0 {
            it.manual = true;
            it.inicio_manual = data_de(&t.start);
        }
        // atraso de nivelamento (décimos de minuto)
        it.atraso_nivel = (t.leveling_delay / 600.0 / horas_dia).round().max(0.0) as i64;
    }

    // ---- recursos de trabalho -> funções; atribuições -> composições ----
    let mut funcao_por_uid: HashMap<i64, String> = HashMap::new();
    let mut usados = std::collections::HashSet::new();
    for r in x.resources.lista.iter().filter(|r| r.tipo == 1 && !r.name.trim().is_empty() && r.uid > 0) {
        let base: String = if !r.initials.trim().is_empty() { r.initials.trim().to_uppercase() } else {
            r.name.chars().filter(|c| c.is_alphanumeric()).take(3).collect::<String>().to_uppercase()
        };
        let mut codigo = base.clone();
        let mut k = 2;
        while usados.contains(&codigo) || p.mao_obra.iter().any(|m| m.codigo == codigo && m.funcao != r.name.trim()) {
            codigo = format!("{base}{k}");
            k += 1;
        }
        usados.insert(codigo.clone());
        if !p.mao_obra.iter().any(|m| m.codigo == codigo) {
            let nid = p.mao_obra.iter().map(|m| m.id).max().unwrap_or(0) + 1;
            p.mao_obra.push(MaoObra { id: nid, ordem: nid, codigo: codigo.clone(), funcao: r.name.trim().to_string(),
                                      regime: "PJ".into(), valor: r.standard_rate, obs: "Importado do MS Project".into() });
        }
        funcao_por_uid.insert(r.uid, codigo);
    }
    let mut sid = 1;
    let mut cid = 1;
    for (codigo, t) in &info {
        if t.summary == 1 {
            continue;
        }
        let serv = format!("S{}", codigo.replace(['E', '.'], ""));
        p.servicos.push(Servico {
            id: sid, ordem: sid, codigo: serv.clone(), sub: codigo.clone(), descricao: format!("Execução — {}", t.name.trim()),
            un: "vb".into(), qtd: "1".into(), status: if t.percent_complete >= 100.0 { "Concluído".into() }
                else if t.percent_complete > 0.0 { "Em andamento".into() } else { "Não iniciado".into() },
            inicio_real: data_de(&t.actual_start), fim_real: data_de(&t.actual_finish),
            pct: (t.percent_complete / 100.0).clamp(0.0, 1.0), obs: t.notes.chars().take(500).collect(), ..Default::default()
        });
        sid += 1;
        for a in x.assignments.lista.iter().filter(|a| a.task_uid == t.uid) {
            let Some(f) = funcao_por_uid.get(&a.resource_uid) else { continue };
            let horas = horas_de(&a.work);
            if horas <= 0.0 {
                continue;
            }
            p.composicoes.push(Composicao { id: cid, ordem: cid, servico: serv.clone(), tipo: Tipo::MaoObra, insumo: f.clone(),
                                            coef: format!("{:.2}", horas), obs: "Importado do MS Project".into() });
            cid += 1;
        }
    }
    let _ = calendario_do_projeto(&p).eh_util(p.config.data_inicio); // valida o calendário
    let _ = p.config.data_inicio.weekday();
    Ok(p)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn duracoes() {
        assert_eq!(horas_de("PT40H0M0S"), 40.0);
        assert_eq!(horas_de("PT8H30M0S"), 8.5);
        assert_eq!(horas_de("P2DT4H0M0S"), 52.0);
        assert_eq!(duracao_xml(8.5), "PT8H30M0S");
    }
}
