//! Motor de cronograma no estilo do MS Project (método do caminho crítico).
//!
//! - As linhas programáveis são as **sub-etapas** e as **etapas sem sub-etapas**. Etapas com
//!   sub-etapas são resumos: início = menor início, fim = maior fim, crítica se alguma filha for.
//! - Vínculos: TI (término-início), II (início-início), TT (término-término) e IT (início-término),
//!   com atraso (+n) ou antecipação (−n) em dias úteis. Uma predecessora que é etapa com sub-etapas vale
//!   como vínculo com cada sub-etapa dela; predecessoras da própria etapa valem para todas as suas sub-etapas.
//! - Restrições: o mais cedo possível (padrão), não iniciar antes de, iniciar em, terminar em,
//!   não terminar depois de; e data-limite (prazo) por linha.
//! - Marco = duração 0.
//! - Passada para frente (datas mais cedo), passada para trás (datas mais tarde), folga total, folga
//!   livre e caminho crítico (folga total ≤ 0).
//!
//! As contas são feitas em "dias úteis numerados" ([`LinhaDoTempo`]): `s` é o início (começo do dia `s`)
//! e `f = s + duração` é o fim (começo do dia seguinte ao último dia trabalhado).

use std::collections::{HashMap, HashSet, VecDeque};

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::datas::{Calendario, LinhaDoTempo};
use crate::modelo::{eh_sub, etapa_de, ItemEap};

/// Tipo de vínculo entre tarefas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TipoVinculo {
    /// Término-início (a sucessora começa depois que a predecessora termina).
    TI,
    /// Início-início.
    II,
    /// Término-término.
    TT,
    /// Início-término.
    IT,
}

impl TipoVinculo {
    pub fn sigla(self) -> &'static str {
        match self {
            TipoVinculo::TI => "TI",
            TipoVinculo::II => "II",
            TipoVinculo::TT => "TT",
            TipoVinculo::IT => "IT",
        }
    }
    fn de(sigla: &str) -> Option<Self> {
        match sigla.to_ascii_uppercase().as_str() {
            "TI" | "FS" => Some(TipoVinculo::TI),
            "II" | "SS" => Some(TipoVinculo::II),
            "TT" | "FF" => Some(TipoVinculo::TT),
            "IT" | "SF" => Some(TipoVinculo::IT),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Vinculo {
    pub codigo: String,
    pub tipo: TipoVinculo,
    /// Atraso (+) ou antecipação (−) em dias úteis.
    pub lag: i64,
}

/// Lê o texto de predecessoras ("E03.01; E04.01II+2; E05TT-1"). Itens inválidos são ignorados.
pub fn ler_vinculos(texto: &str) -> Vec<Vinculo> {
    texto.split([';', ',']).filter_map(|item| {
        let mut t = item.trim().replace(' ', "");
        if t.is_empty() {
            return None;
        }
        // atraso/antecipação no fim: +3, -2, +3d, +3du
        let mut lag = 0;
        let sem_unidade = t.trim_end_matches(|c: char| c == 'd' || c == 'u' || c == 'D' || c == 'U').to_string();
        if let Some(pos) = sem_unidade.rfind(['+', '-']) {
            if pos > 0 {
                if let Ok(v) = sem_unidade[pos..].replace(',', ".").parse::<f64>() {
                    lag = v.round() as i64;
                    t = sem_unidade[..pos].to_string();
                }
            }
        }
        // tipo nas duas últimas letras (só se sobrar código)
        let mut tipo = TipoVinculo::TI;
        if t.len() > 2 {
            if let Some(tp) = TipoVinculo::de(&t[t.len() - 2..]) {
                tipo = tp;
                t.truncate(t.len() - 2);
            }
        }
        Some(Vinculo { codigo: t, tipo, lag })
    }).collect()
}

/// Escreve os vínculos no formato do campo (TI sem atraso aparece só como o código).
pub fn escrever_vinculos(v: &[Vinculo]) -> String {
    v.iter().map(|x| {
        let tipo = if x.tipo == TipoVinculo::TI && x.lag != 0 || x.tipo != TipoVinculo::TI { x.tipo.sigla() } else { "" };
        let lag = if x.lag > 0 { format!("+{}", x.lag) } else if x.lag < 0 { x.lag.to_string() } else { String::new() };
        format!("{}{}{}", x.codigo, tipo, lag)
    }).collect::<Vec<_>>().join("; ")
}

/// Vínculos de uma linha: o campo novo ou, se vazio, o formato antigo (pred1..3 + defasagem).
pub fn vinculos_do_item(it: &ItemEap) -> Vec<Vinculo> {
    if !it.predecessoras.trim().is_empty() {
        return ler_vinculos(&it.predecessoras);
    }
    [&it.pred1, &it.pred2, &it.pred3].iter().map(|s| s.trim()).filter(|s| !s.is_empty())
        .map(|c| Vinculo { codigo: c.to_string(), tipo: TipoVinculo::TI, lag: it.defasagem.max(0) }).collect()
}

/// Converte o formato antigo para o campo `predecessoras` (uma vez, ao abrir o arquivo).
pub fn migrar_formato_antigo(eap: &mut [ItemEap]) {
    for it in eap.iter_mut() {
        if it.predecessoras.trim().is_empty() && (!it.pred1.is_empty() || !it.pred2.is_empty() || !it.pred3.is_empty()) {
            it.predecessoras = escrever_vinculos(&vinculos_do_item(it));
        }
        it.pred1.clear();
        it.pred2.clear();
        it.pred3.clear();
        it.defasagem = 0;
    }
}

/// Troca um código dentro do texto de predecessoras (renomeação em cascata).
pub fn renomear_em_vinculos(texto: &str, antigo: &str, novo: &str) -> String {
    let mut v = ler_vinculos(texto);
    let mut mudou = false;
    for x in v.iter_mut() {
        if x.codigo == antigo {
            x.codigo = novo.to_string();
            mudou = true;
        }
    }
    if mudou { escrever_vinculos(&v) } else { texto.to_string() }
}

/// Resultado da programação de uma linha da EAP.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Programado {
    pub ini: Option<NaiveDate>,
    pub fim: Option<NaiveDate>,
    /// Início e fim mais tarde (sem atrasar o projeto nem estourar data-limite).
    pub ini_tarde: Option<NaiveDate>,
    pub fim_tarde: Option<NaiveDate>,
    pub marco: bool,
    pub folga_total: i64,
    pub folga_livre: i64,
    pub critico: bool,
    pub avisos: Vec<String>,
    /// Dias úteis numerados (para o Gantt e para a rede).
    pub s: i64,
    pub f: i64,
}

struct Aresta {
    de: usize,
    para: usize,
    tipo: TipoVinculo,
    lag: i64,
}

/// Andamento real de uma linha da EAP (vem dos serviços dela: datas reais e % concluído).
#[derive(Debug, Clone, Copy, Default)]
pub struct Andamento {
    /// Início real (o mais cedo dos serviços).
    pub inicio_real: Option<NaiveDate>,
    /// Término real: só quando todos os serviços da linha estão concluídos.
    pub fim_real: Option<NaiveDate>,
    /// Fração concluída (0 a 1).
    pub pct: f64,
}

/// Programa a EAP inteira só pelo plano (sem datas reais). Devolve um item por linha, na mesma ordem.
pub fn programar(eap: &[ItemEap], cal: &Calendario, inicio: NaiveDate) -> Vec<Programado> {
    programar_com(eap, cal, inicio, &[], None)
}

/// Programa a EAP considerando o andamento real (mesma ordem da EAP; pode ser vazio) e a data de status:
/// - tarefa com início real começa nessa data;
/// - tarefa concluída termina no término real (e deixa de ser crítica);
/// - tarefa começada e não concluída tem o restante reprogramado a partir da data de status
///   (`hoje`), como o "reprogramar trabalho não concluído" do MS Project.
pub fn programar_com(eap: &[ItemEap], cal: &Calendario, inicio: NaiveDate, andamento: &[Andamento],
                     hoje: Option<NaiveDate>) -> Vec<Programado> {
    let tl = LinhaDoTempo::nova(cal, inicio);
    let n = eap.len();
    let mut out = vec![Programado::default(); n];
    let cod = |i: usize| eap[i].codigo.trim();

    // ---- índice dos códigos e quem tem sub-etapas ----
    let mut indice: HashMap<&str, usize> = HashMap::new();
    let mut subs_de: HashMap<&str, Vec<usize>> = HashMap::new();
    for i in 0..n {
        let c = cod(i);
        if c.is_empty() {
            continue;
        }
        if indice.insert(c, i).is_some() {
            out[i].avisos.push(format!("Código {c} repetido na EAP"));
        }
        if eh_sub(c) {
            subs_de.entry(etapa_de(c)).or_default().push(i);
        }
    }
    let eh_folha = |i: usize| !cod(i).is_empty() && (eh_sub(cod(i)) || !subs_de.contains_key(cod(i)));
    let folhas: Vec<usize> = (0..n).filter(|&i| eh_folha(i)).collect();
    // folhas que um código representa
    let expandir = |c: &str| -> Option<Vec<usize>> {
        let &i = indice.get(c)?;
        Some(if eh_folha(i) { vec![i] } else { subs_de[c].clone() })
    };

    // ---- arestas ----
    let mut arestas: Vec<Aresta> = Vec::new();
    for &i in &folhas {
        let c = cod(i);
        let mut vinc = vinculos_do_item(&eap[i]);
        // predecessoras da etapa-mãe valem para as sub-etapas
        if eh_sub(c) {
            if let Some(&m) = indice.get(etapa_de(c)) {
                vinc.extend(vinculos_do_item(&eap[m]));
            }
        }
        for v in vinc {
            if v.codigo == c || (eh_sub(c) && v.codigo == etapa_de(c)) {
                out[i].avisos.push(format!("Predecessora {} é a própria linha ou a sua etapa", v.codigo));
                continue;
            }
            match expandir(&v.codigo) {
                Some(origens) => {
                    for o in origens {
                        if o != i {
                            arestas.push(Aresta { de: o, para: i, tipo: v.tipo, lag: v.lag });
                        }
                    }
                }
                None => out[i].avisos.push(format!("Predecessora {} não existe", v.codigo)),
            }
        }
    }
    let mut entra: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut sai: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (k, a) in arestas.iter().enumerate() {
        entra[a.para].push(k);
        sai[a.de].push(k);
    }

    // ---- ordem topológica (Kahn); quem sobrar está num ciclo ----
    let mut grau: Vec<usize> = (0..n).map(|i| entra[i].len()).collect();
    let mut fila: VecDeque<usize> = folhas.iter().copied().filter(|&i| grau[i] == 0).collect();
    let mut ordem = Vec::with_capacity(folhas.len());
    while let Some(i) = fila.pop_front() {
        ordem.push(i);
        for &k in &sai[i] {
            let j = arestas[k].para;
            grau[j] -= 1;
            if grau[j] == 0 {
                fila.push_back(j);
            }
        }
    }
    let em_ordem: HashSet<usize> = ordem.iter().copied().collect();
    let em_ciclo: Vec<usize> = folhas.iter().copied().filter(|i| !em_ordem.contains(i)).collect();
    for &i in &em_ciclo {
        out[i].avisos.push("Ciclo de predecessoras (uma linha depende dela mesma)".into());
        ordem.push(i);
    }
    let ciclo: HashSet<usize> = em_ciclo.into_iter().collect();

    // ---- passada para frente ----
    let dur = |i: usize| eap[i].duracao.max(0);
    let restr = |i: usize| (eap[i].restricao.trim().to_string(), eap[i].restricao_data);
    let mut s = vec![0i64; n];
    let mut f = vec![0i64; n];
    let mut concluida = vec![false; n];
    // início mais cedo permitido só pelos vínculos (para avisar tarefas manuais e restrições rígidas)
    let mut cedo_vinc = vec![i64::MIN; n];
    for &i in &ordem {
        let d = dur(i);
        let mut ini = 0i64;
        for &k in &entra[i] {
            let a = &arestas[k];
            if ciclo.contains(&a.de) && ciclo.contains(&i) {
                continue; // vínculos dentro do ciclo são ignorados
            }
            let limite = match a.tipo {
                TipoVinculo::TI => f[a.de] + a.lag,
                TipoVinculo::II => s[a.de] + a.lag,
                TipoVinculo::TT => f[a.de] + a.lag - d,
                TipoVinculo::IT => s[a.de] + a.lag - d,
            };
            ini = ini.max(limite);
            cedo_vinc[i] = cedo_vinc[i].max(limite);
        }
        let (r, rd) = restr(i);
        if let Some(rd) = rd {
            let k = tl.indice(rd);
            match r.as_str() {
                "Não iniciar antes de" => ini = ini.max(k),
                "Iniciar em" => ini = k,
                "Terminar em" => ini = k + 1 - d,
                _ => {}
            }
        }
        // atraso de nivelamento: empurra o início, como o "atraso de redistribuição" do MS Project
        ini += eap[i].atraso_nivel.max(0);
        // agendamento manual: a data digitada manda
        if eap[i].manual {
            if let Some(dm) = eap[i].inicio_manual {
                ini = tl.indice(dm);
            }
        }
        let mut fim = ini + d;
        // andamento real
        if let Some(a) = andamento.get(i) {
            if let Some(ir) = a.inicio_real {
                ini = tl.indice(ir);
                fim = ini + d;
            }
            if let Some(fr) = a.fim_real {
                fim = (tl.indice(fr) + 1).max(ini);
                concluida[i] = true;
            } else if a.inicio_real.is_some() {
                if let Some(h) = hoje {
                    // o que falta (em dias) é feito a partir da data de status
                    let falta = (d as f64 * (1.0 - a.pct.clamp(0.0, 1.0))).ceil() as i64;
                    fim = fim.max(tl.indice(h) + falta);
                }
            }
        }
        s[i] = ini;
        f[i] = fim;
    }
    // duração efetiva (pode mudar com as datas reais); usada na passada para trás
    let dur = |i: usize| f[i] - s[i];
    let fim_projeto = folhas.iter().map(|&i| f[i]).max().unwrap_or(0);

    // ---- passada para trás ----
    let mut lf = vec![fim_projeto; n];
    for &i in ordem.iter().rev() {
        let d = dur(i);
        let mut tarde = fim_projeto;
        // data-limite e "não terminar depois de" limitam o fim mais tarde
        if let Some(dl) = eap[i].data_limite {
            tarde = tarde.min(tl.indice(dl) + if tl.data(tl.indice(dl)) == dl { 1 } else { 0 });
        }
        let (r, rd) = restr(i);
        if let (Some(rd), true) = (rd, r == "Não terminar depois de") {
            tarde = tarde.min(tl.indice(rd) + if tl.data(tl.indice(rd)) == rd { 1 } else { 0 });
        }
        for &k in &sai[i] {
            let a = &arestas[k];
            if ciclo.contains(&a.para) && ciclo.contains(&i) {
                continue;
            }
            let j = a.para;
            let (ls_j, lf_j) = (lf[j] - dur(j), lf[j]);
            let limite = match a.tipo {
                TipoVinculo::TI => ls_j - a.lag,
                TipoVinculo::II => ls_j - a.lag + d,
                TipoVinculo::TT => lf_j - a.lag,
                TipoVinculo::IT => lf_j - a.lag + d,
            };
            tarde = tarde.min(limite);
        }
        lf[i] = tarde;
    }

    // ---- folgas, datas e avisos das folhas ----
    let data_ini = |k: i64| tl.data(k);
    let data_fim = |s: i64, f: i64| if f > s { tl.data(f - 1) } else { tl.data((s - 1).max(0)) };
    for &i in &folhas {
        let d = dur(i);
        let ls = lf[i] - d;
        let folga_livre = if sai[i].is_empty() {
            fim_projeto - f[i]
        } else {
            sai[i].iter().map(|&k| {
                let a = &arestas[k];
                let j = a.para;
                match a.tipo {
                    TipoVinculo::TI => s[j] - a.lag - f[i],
                    TipoVinculo::II => s[j] - a.lag - s[i],
                    TipoVinculo::TT => f[j] - a.lag - f[i],
                    TipoVinculo::IT => f[j] - a.lag - s[i],
                }
            }).min().unwrap_or(0)
        };
        let p = &mut out[i];
        p.s = s[i];
        p.f = f[i];
        p.marco = d == 0;
        p.ini = Some(if d == 0 { data_fim(s[i], f[i]) } else { data_ini(s[i]) });
        p.fim = Some(data_fim(s[i], f[i]));
        p.ini_tarde = Some(if d == 0 { data_fim(ls, lf[i]) } else { data_ini(ls) });
        p.fim_tarde = Some(data_fim(ls, lf[i]));
        p.folga_total = ls - s[i];
        p.folga_livre = folga_livre.max(0);
        p.critico = p.folga_total <= 0 && !concluida[i];
        if eap[i].manual && eap[i].inicio_manual.is_some() && cedo_vinc[i] > s[i] {
            p.avisos.push("Tarefa manual começa antes do que as predecessoras permitem".into());
        }
        if let (Some(dl), Some(fim)) = (eap[i].data_limite, p.fim) {
            if fim > dl {
                p.avisos.push(format!("Termina depois da data-limite ({})", dl.format("%d/%m/%Y")));
            }
        }
        let (r, rd) = restr(i);
        if let (Some(rd), Some(fim)) = (rd, p.fim) {
            if r == "Não terminar depois de" && fim > rd {
                p.avisos.push(format!("Termina depois da restrição ({})", rd.format("%d/%m/%Y")));
            }
            if r == "Iniciar em" || r == "Terminar em" {
                // restrição rígida que contraria uma predecessora
                let cedo_pelos_vinculos = entra[i].iter().map(|&k| {
                    let a = &arestas[k];
                    match a.tipo {
                        TipoVinculo::TI => f[a.de] + a.lag,
                        TipoVinculo::II => s[a.de] + a.lag,
                        TipoVinculo::TT => f[a.de] + a.lag - d,
                        TipoVinculo::IT => s[a.de] + a.lag - d,
                    }
                }).max().unwrap_or(i64::MIN);
                if cedo_pelos_vinculos > s[i] {
                    p.avisos.push(format!("A restrição \"{r}\" contraria as predecessoras"));
                }
            }
        } else if !r.is_empty() && r != "O mais cedo possível" {
            p.avisos.push(format!("Restrição \"{r}\" sem data"));
        }
    }

    // ---- etapas com sub-etapas: resumo ----
    for i in 0..n {
        if cod(i).is_empty() || eh_folha(i) {
            continue;
        }
        let filhas = &subs_de[cod(i)];
        let p = Programado {
            ini: filhas.iter().filter_map(|&j| out[j].ini).min(),
            fim: filhas.iter().filter_map(|&j| out[j].fim).max(),
            ini_tarde: filhas.iter().filter_map(|&j| out[j].ini_tarde).min(),
            fim_tarde: filhas.iter().filter_map(|&j| out[j].fim_tarde).max(),
            marco: false,
            folga_total: filhas.iter().map(|&j| out[j].folga_total).min().unwrap_or(0),
            folga_livre: filhas.iter().map(|&j| out[j].folga_livre).min().unwrap_or(0),
            critico: filhas.iter().any(|&j| out[j].critico),
            avisos: std::mem::take(&mut out[i].avisos),
            s: filhas.iter().map(|&j| s[j]).min().unwrap_or(0),
            f: filhas.iter().map(|&j| f[j]).max().unwrap_or(0),
        };
        let mut p = p;
        if let (Some(dl), Some(fim)) = (eap[i].data_limite, p.fim) {
            if fim > dl {
                p.avisos.push(format!("Termina depois da data-limite ({})", dl.format("%d/%m/%Y")));
            }
        }
        out[i] = p;
    }
    out
}

#[cfg(test)]
mod testes {
    use super::*;

    fn it(c: &str, pred: &str, dur: i64) -> ItemEap {
        ItemEap { codigo: c.into(), predecessoras: pred.into(), duracao: dur, ..Default::default() }
    }
    fn d(a: i32, m: u32, dia: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(a, m, dia).unwrap()
    }

    #[test]
    fn leitura_dos_vinculos() {
        let v = ler_vinculos("E03.01; E04.01II+2 ; E05TT-1;E06.02FS");
        assert_eq!(v.len(), 4);
        assert_eq!(v[1], Vinculo { codigo: "E04.01".into(), tipo: TipoVinculo::II, lag: 2 });
        assert_eq!(v[2], Vinculo { codigo: "E05".into(), tipo: TipoVinculo::TT, lag: -1 });
        assert_eq!(v[3].tipo, TipoVinculo::TI);
        assert_eq!(escrever_vinculos(&v), "E03.01; E04.01II+2; E05TT-1; E06.02");
    }

    #[test]
    fn tipos_de_vinculo_e_caminho_critico() {
        // segunda 04/01/2027; A 5 dias; B começa junto com A (+2); C termina junto com A; M marco depois de B
        let eap = vec![
            it("E01", "", 0), it("E01.01", "", 5), it("E01.02", "E01.01II+2", 2), it("E01.03", "E01.01TT", 3),
            it("E01.04", "E01.02", 0),
        ];
        let cal = Calendario::novo([]);
        let p = programar(&eap, &cal, d(2027, 1, 4));
        assert_eq!(p[1].ini, Some(d(2027, 1, 4)));
        assert_eq!(p[1].fim, Some(d(2027, 1, 8)));
        assert_eq!(p[2].ini, Some(d(2027, 1, 6))); // II+2
        assert_eq!(p[3].fim, Some(d(2027, 1, 8))); // TT
        assert_eq!(p[3].ini, Some(d(2027, 1, 6)));
        assert!(p[4].marco);
        assert_eq!(p[4].fim, Some(d(2027, 1, 7))); // marco no fim de B
        assert!(p[1].critico);
        assert!(!p[2].critico && p[2].folga_total == 1);
        assert_eq!(p[0].ini, Some(d(2027, 1, 4)));
        assert_eq!(p[0].fim, Some(d(2027, 1, 8)));
    }

    #[test]
    fn restricoes_e_data_limite() {
        let mut eap = vec![it("E01", "", 3), it("E02", "E01", 2)];
        eap[1].restricao = "Não iniciar antes de".into();
        eap[1].restricao_data = Some(d(2027, 1, 13));
        eap[1].data_limite = Some(d(2027, 1, 13));
        let p = programar(&eap, &Calendario::novo([]), d(2027, 1, 4));
        assert_eq!(p[1].ini, Some(d(2027, 1, 13)));
        assert_eq!(p[1].fim, Some(d(2027, 1, 14)));
        assert!(p[1].avisos.iter().any(|a| a.contains("data-limite")));
        assert!(p[1].folga_total < 0);
    }
}
