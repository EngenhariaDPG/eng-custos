//! Calendário de trabalho e dias úteis.
//!
//! O calendário do projeto define quais dias da semana são trabalhados (padrão: segunda a sexta),
//! os feriados/recessos (dias não trabalhados) e as exceções trabalhadas (ex.: um sábado de mutirão).
//! As funções equivalem ao DIATRABALHO (WORKDAY) e DIATRABALHOTOTAL (NETWORKDAYS) do Excel.

use std::cell::RefCell;
use std::collections::HashSet;

use chrono::{Datelike, Duration, NaiveDate};

#[derive(Debug, Clone)]
pub struct Calendario {
    feriados: HashSet<NaiveDate>,
    /// Datas trabalhadas mesmo caindo em dia de folga (sábado de mutirão etc.).
    extras: HashSet<NaiveDate>,
    /// Dias trabalhados de segunda (0) a domingo (6).
    semana: [bool; 7],
}

impl Default for Calendario {
    fn default() -> Self {
        Self::novo(std::iter::empty())
    }
}

impl Calendario {
    /// Calendário segunda a sexta com os feriados informados.
    pub fn novo<I: IntoIterator<Item = NaiveDate>>(feriados: I) -> Self {
        Self { feriados: feriados.into_iter().collect(), extras: HashSet::new(),
               semana: [true, true, true, true, true, false, false] }
    }

    /// Define os dias trabalhados por uma máscara de 7 caracteres, de segunda a domingo ("1111110" = seg a sáb).
    /// Máscara inválida ou sem nenhum dia trabalhado mantém segunda a sexta.
    pub fn com_semana(mut self, mascara: &str) -> Self {
        let m: Vec<bool> = mascara.chars().map(|c| c == '1').collect();
        if m.len() == 7 && m.iter().any(|&x| x) {
            self.semana.copy_from_slice(&m);
        }
        self
    }

    /// Acrescenta datas trabalhadas como exceção.
    pub fn com_extras<I: IntoIterator<Item = NaiveDate>>(mut self, extras: I) -> Self {
        self.extras.extend(extras);
        self
    }

    pub fn eh_util(&self, d: NaiveDate) -> bool {
        if self.extras.contains(&d) {
            return true;
        }
        self.semana[d.weekday().num_days_from_monday() as usize] && !self.feriados.contains(&d)
    }

    /// Como o WORKDAY do Excel: anda `n` dias úteis a partir de `d` (n pode ser negativo).
    pub fn dia_util(&self, d: NaiveDate, n: i64) -> NaiveDate {
        let passo = if n >= 0 { 1 } else { -1 };
        let mut restante = n.abs();
        let mut atual = d;
        let mut guarda = 0;
        while restante > 0 && guarda < 200_000 {
            atual += Duration::days(passo);
            if self.eh_util(atual) {
                restante -= 1;
            }
            guarda += 1;
        }
        atual
    }

    /// Como o NETWORKDAYS do Excel: dias úteis entre as datas, contando as duas pontas.
    pub fn dias_uteis(&self, ini: NaiveDate, fim: NaiveDate) -> i64 {
        if fim < ini {
            return -self.dias_uteis(fim, ini);
        }
        let mut n = 0;
        let mut d = ini;
        while d <= fim {
            if self.eh_util(d) {
                n += 1;
            }
            d += Duration::days(1);
        }
        n
    }

    /// Primeiro dia útil igual ou posterior à data.
    pub fn proximo_util(&self, d: NaiveDate) -> NaiveDate {
        if self.eh_util(d) { d } else { self.dia_util(d, 1) }
    }
}

/// Linha do tempo em "dias úteis numerados": o dia 0 é o primeiro dia útil do projeto.
/// O motor de cronograma faz as contas em números inteiros e converte para datas no fim.
pub struct LinhaDoTempo<'a> {
    cal: &'a Calendario,
    dia0: NaiveDate,
    dias: RefCell<Vec<NaiveDate>>,
}

impl<'a> LinhaDoTempo<'a> {
    pub fn nova(cal: &'a Calendario, inicio: NaiveDate) -> Self {
        let dia0 = cal.proximo_util(inicio);
        Self { cal, dia0, dias: RefCell::new(vec![dia0]) }
    }

    /// Data do dia útil número `k` (k negativo = antes do início).
    pub fn data(&self, k: i64) -> NaiveDate {
        if k < 0 {
            return self.cal.dia_util(self.dia0, k);
        }
        let k = k as usize;
        let mut dias = self.dias.borrow_mut();
        while dias.len() <= k {
            let ultimo = *dias.last().unwrap();
            dias.push(self.cal.dia_util(ultimo, 1));
        }
        dias[k]
    }

    /// Número do primeiro dia útil igual ou posterior à data.
    pub fn indice(&self, d: NaiveDate) -> i64 {
        if d <= self.dia0 {
            return -(self.cal.dias_uteis(d, self.dia0) - 1).max(0);
        }
        // busca no vetor já calculado; se faltar, estende
        let mut k = 0usize;
        loop {
            let dk = self.data(k as i64);
            if dk >= d {
                return k as i64;
            }
            k += 1;
            if k > 100_000 {
                return k as i64;
            }
        }
    }
}

/// Segunda-feira da semana da data.
pub fn segunda(d: NaiveDate) -> NaiveDate {
    d - Duration::days(d.weekday().num_days_from_monday() as i64)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn d(a: i32, m: u32, dia: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(a, m, dia).unwrap()
    }

    #[test]
    fn workday_e_networkdays() {
        let cal = Calendario::novo([d(2027, 2, 8), d(2027, 2, 9)]); // carnaval
        // sexta 05/02 + 1 dia útil pula fim de semana e carnaval -> quarta 10/02
        assert_eq!(cal.dia_util(d(2027, 2, 5), 1), d(2027, 2, 10));
        assert_eq!(cal.dia_util(d(2027, 2, 10), -1), d(2027, 2, 5));
        assert_eq!(cal.dias_uteis(d(2027, 1, 4), d(2027, 1, 8)), 5);
        assert_eq!(segunda(d(2027, 1, 7)), d(2027, 1, 4));
    }

    #[test]
    fn sabado_trabalhado_e_linha_do_tempo() {
        let cal = Calendario::novo([]).com_semana("1111110"); // seg a sáb
        assert_eq!(cal.dia_util(d(2027, 1, 8), 1), d(2027, 1, 9));
        let cal = Calendario::novo([]).com_extras([d(2027, 1, 9)]);
        assert!(cal.eh_util(d(2027, 1, 9)));
        let l = LinhaDoTempo::nova(&cal, d(2027, 1, 4));
        assert_eq!(l.data(5), d(2027, 1, 9)); // seg..sex + sábado extra
        assert_eq!(l.indice(d(2027, 1, 10)), 6); // domingo -> próximo útil (segunda 11)
        assert_eq!(l.data(6), d(2027, 1, 11));
    }
}
