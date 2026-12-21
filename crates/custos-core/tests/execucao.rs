//! Testes do motor de execução (tarefas, pendências, ferramentas, qualificações, valor agregado).

use chrono::NaiveDate;
use custos_core::{calcular, modelos, Apontamento, Tipo};

fn d(a: i32, m: u32, dia: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(a, m, dia).unwrap()
}

fn idx(p: &custos_core::Projeto, cod: &str) -> usize {
    p.servicos.iter().position(|s| s.codigo == cod).unwrap()
}

#[test]
fn pendencias_do_exemplo() {
    let p = modelos::exemplo_elevador();
    let r = calcular(&p, d(2026, 12, 12));
    let ex = &r.execucao;
    // S0502 (elementos de torre): material não recebido, 1 soldador qualificado de 2, predecessora aberta
    let s = &ex.servicos[idx(&p, "S0502")];
    assert_eq!(s.status, "Bloqueado");
    assert!(s.pendencias.iter().any(|x| x.tipo == "Material"));
    assert!(s.pendencias.iter().any(|x| x.tipo == "Qualificação" && x.descricao.starts_with("Q05")), "{:?}", s.pendencias);
    assert!(s.pendencias.iter().any(|x| x.tipo == "Predecessora"));
    // paquímetro (2 unidades) disputado por E03.02 e E04.01 na mesma semana
    let f003 = p.ferramentas.iter().position(|f| f.codigo == "F003").unwrap();
    assert!(!ex.ferramentas[f003].semanas_em_falta.is_empty());
    // calibração do paquímetro vence (31/03) antes do fim da montagem (12/04)
    assert!(ex.ferramentas[f003].calibracao_vencida);
    // S0101 só tem o pré-requisito manual de aprovação do escopo
    let s1 = &ex.servicos[idx(&p, "S0101")];
    assert_eq!(s1.pendencias.len(), 1);
    assert!(s1.pendencias[0].manual);
}

#[test]
fn liberacao_e_valor_agregado() {
    let mut p = modelos::exemplo_elevador();
    // atende o pré-requisito do S0101 -> liberado
    for pr in p.pre_requisitos.iter_mut().filter(|x| x.servico == "S0101") {
        pr.atendido = true;
    }
    let r = calcular(&p, d(2026, 12, 12));
    assert_eq!(r.execucao.servicos[idx(&p, "S0101")].status, "Liberado");

    // linha de base, depois execução de metade do S0101 com 40 h do engenheiro (R$ 150/h)
    p.salvar_linha_base(&r, d(2026, 12, 12));
    let i = idx(&p, "S0101");
    p.servicos[i].status = "Em andamento".into();
    p.servicos[i].pct = 0.5;
    p.apontamentos.push(Apontamento { id: 1, ordem: 1, data: Some(d(2027, 1, 8)), servico: "S0101".into(),
                                      tipo: Tipo::MaoObra, recurso: "P01".into(), quantidade: 40.0, ..Default::default() });
    let r = calcular(&p, d(2027, 1, 8));
    let s = &r.execucao.servicos[i];
    assert_eq!(s.status, "Em andamento");
    assert!((s.custo_real - 6000.0).abs() < 1e-6, "custo real {}", s.custo_real);
    assert!((s.va - 0.5 * s.ont).abs() < 1e-6);
    assert!(s.vp > 0.0 && s.vp < s.ont);
    let res = &r.execucao.resumo;
    assert!(res.tem_base);
    assert!(res.idc > 0.0 && res.idp > 0.0);
    // curva realizada acumula o apontamento a partir da semana de 04/01
    assert!(r.execucao.semanas.iter().any(|w| (w.cr_acum - 6000.0).abs() < 1e-6));
}

#[test]
fn abre_arquivo_da_versao_1_0() {
    // simula um arquivo gravado pela 1.0: sem as tabelas de execução e sem a coluna da linha de base
    let p = modelos::exemplo_elevador();
    let arq = std::env::temp_dir().join("eng_custos_v10.engcusto");
    let _ = std::fs::remove_file(&arq);
    custos_core::arquivo::gravar(&arq, &p).unwrap();
    {
        let con = rusqlite::Connection::open(&arq).unwrap();
        for t in ["ferramentas", "qualificacoes", "epis", "pessoas", "pessoa_qualificacoes", "requisitos",
                  "pre_requisitos", "apontamentos", "linha_base"] {
            con.execute_batch(&format!("DROP TABLE {t}")).unwrap();
        }
        con.execute_batch("ALTER TABLE config DROP COLUMN linha_base_em; ALTER TABLE servicos DROP COLUMN status;").unwrap();
    }
    let lido = custos_core::arquivo::abrir(&arq).unwrap();
    assert!(lido.ferramentas.is_empty() && lido.pessoas.is_empty());
    assert_eq!(lido.servicos.len(), p.servicos.len());
    assert_eq!(lido.servicos[0].status, "");
    // e grava de novo com as tabelas novas
    custos_core::arquivo::gravar(&arq, &lido).unwrap();
    let r = calcular(&lido, d(2026, 12, 12));
    assert!(r.resumo.total > 300_000.0);
}
