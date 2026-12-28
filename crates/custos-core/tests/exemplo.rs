//! Confere o motor contra a planilha Modelo_Custo_PCP_Exemplo_Elevador.xlsx
//! (valores recalculados no LibreOffice).

use chrono::NaiveDate;
use custos_core::{arquivo, calcular, modelos, Tabela};

fn hoje() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 12).unwrap()
}

fn perto(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

#[test]
fn resumo_bate_com_a_planilha() {
    let p = modelos::exemplo_elevador();
    let r = calcular(&p, hoje());
    assert!(r.avisos.is_empty(), "avisos: {:?}", r.avisos);
    let s = &r.resumo;
    assert!(perto(s.custos.mat, 170_763.32, 0.5), "material {}", s.custos.mat);
    assert!(perto(s.custos.con, 18_172.66, 0.5), "consumíveis {}", s.custos.con);
    assert!(perto(s.custos.mo, 68_372.97, 0.5), "MO {}", s.custos.mo);
    assert!(perto(s.custos.eq, 8_865.47, 0.5), "equipamentos {}", s.custos.eq);
    assert!(perto(s.custos.ter, 28_970.68, 0.5), "terceiros {}", s.custos.ter);
    assert!(perto(s.total, 324_044.16, 1.0), "total {}", s.total);
    assert!(perto(s.preco, 462_920.22, 1.0), "preço {}", s.preco);
    assert!(perto(s.hh, 1_787.965, 0.01));
    assert_eq!(s.prazo_du, 82);
    assert_eq!(s.data_fim, NaiveDate::from_ymd_opt(2027, 5, 3));
    assert_eq!(s.pico_pessoas, 6);
    // curva S termina no custo direto
    let ultimo = r.semanas.last().unwrap().acumulado;
    assert!(perto(ultimo, s.direto, 0.5), "curva S {} x direto {}", ultimo, s.direto);
}

#[test]
fn cronograma_bate_com_a_planilha() {
    let p = modelos::exemplo_elevador();
    let r = calcular(&p, hoje());
    let d = |c: &str| {
        let i = p.eap.iter().position(|e| e.codigo == c).unwrap();
        (r.eap[i].ini.unwrap().format("%d/%m").to_string(), r.eap[i].fim.unwrap().format("%d/%m").to_string())
    };
    assert_eq!(d("E02.02"), ("01/02".into(), "31/03".into()));
    assert_eq!(d("E03.01"), ("10/02".into(), "16/02".into()));
    assert_eq!(d("E05"), ("17/02".into(), "09/03".into()));
    assert_eq!(d("E10.01"), ("05/04".into(), "12/04".into()));
    assert_eq!(d("E13.01"), ("27/04".into(), "03/05".into()));
}

#[test]
fn arquivo_ida_e_volta() {
    let p = modelos::exemplo_elevador();
    let dir = std::env::temp_dir().join("eng_custos_teste.engcusto");
    let _ = std::fs::remove_file(&dir);
    arquivo::gravar(&dir, &p).unwrap();
    let lido = arquivo::abrir(&dir).unwrap();
    assert_eq!(p, lido);
}

#[test]
fn renomear_etapa_atualiza_referencias() {
    let mut p = modelos::exemplo_elevador();
    let mut e05 = p.eap.iter().find(|e| e.codigo == "E05").unwrap().clone();
    e05.codigo = "E50".into();
    p.salvar_registro(Tabela::Eap, serde_json::to_value(&e05).unwrap(), None).unwrap();
    assert!(p.eap.iter().any(|e| e.codigo == "E50.02"));
    assert!(p.servicos.iter().any(|s| s.sub == "E50.02"));
    assert!(p.eap.iter().any(|e| custos_core::cronograma::ler_vinculos(&e.predecessoras).iter().any(|v| v.codigo == "E50")));
    let r = calcular(&p, hoje());
    assert!(r.avisos.is_empty(), "{:?}", r.avisos);
}

#[test]
fn predecessora_abaixo_e_ciclo() {
    let mut p = modelos::em_branco();
    // sub-etapa nova que depende de outra cadastrada DEPOIS dela (a planilha não aceitava)
    p.eap.push(custos_core::ItemEap { id: 3, ordem: 3, codigo: "E01.02".into(), pred1: "E01.03".into(), duracao: 2,
                                      ..Default::default() });
    p.eap.push(custos_core::ItemEap { id: 4, ordem: 4, codigo: "E01.03".into(), pred1: "E01.01".into(), duracao: 3,
                                      ..Default::default() });
    let r = calcular(&p, hoje());
    assert!(r.eap[2].ini > r.eap[3].fim);
    // ciclo
    p.eap[1].pred1 = "E01.02".into();
    let r = calcular(&p, hoje());
    assert!(r.eap.iter().any(|e| e.avisos.iter().any(|a| a.contains("Ciclo"))));
}

#[test]
fn caminho_critico_do_exemplo() {
    let p = modelos::exemplo_elevador();
    let r = calcular(&p, hoje());
    let linha = |c: &str| &r.eap[p.eap.iter().position(|e| e.codigo == c).unwrap()];
    for (e, c) in p.eap.iter().zip(r.eap.iter()) {
        println!("{:7} {:>4} {:>4} folga {:>3} {}", e.codigo, c.s, c.f, c.folga_total, if c.critico { "CRÍTICA" } else { "" });
    }
    // a fabricação do mastro comanda o prazo; a espera das compras tem 2 dias de folga e a usinagem, 29
    assert!(linha("E05.02").critico);
    assert_eq!(linha("E02.02").folga_total, 2);
    assert!(linha("E10.01").critico);
    assert!(!linha("E04.01").critico && linha("E04.01").folga_total > 0);
    // marco de entrega no fim do projeto, dentro da data-limite (07/05)
    let m = linha("E14.02");
    assert!(m.marco);
    assert_eq!(m.fim, NaiveDate::from_ymd_opt(2027, 5, 3));
    assert!(m.avisos.is_empty(), "{:?}", m.avisos);
}

/// Exporta o exemplo para XML do MS Project, importa de volta e confere que o cronograma se mantém.
#[test]
fn xml_do_ms_project_ida_e_volta() {
    use custos_core::mspdi;
    let p = modelos::exemplo_elevador();
    let r = calcular(&p, hoje());
    let xml = mspdi::exportar(&p, &r);
    assert!(xml.contains("<PredecessorLink>"));
    assert!(xml.contains("<Milestone>1</Milestone>"));
    assert!(xml.contains("<Assignment>"));
    std::fs::write(std::env::temp_dir().join("exemplo_elevador_msproject.xml"), &xml).unwrap();

    let q = mspdi::importar(&xml, modelos::em_branco()).expect("importar");
    let r2 = calcular(&q, hoje());
    // mesmas linhas da EAP, mesmos códigos e mesmo término
    assert_eq!(q.eap.len(), p.eap.len());
    assert_eq!(r2.resumo.data_fim, r.resumo.data_fim, "término após importar");
    assert_eq!(r2.resumo.prazo_du, r.resumo.prazo_du);
    // as HH voltam como composições de mão de obra
    assert!(perto(r2.resumo.hh, r.resumo.hh, 0.5), "HH {} x {}", r2.resumo.hh, r.resumo.hh);
    for ((it, a), b) in p.eap.iter().zip(r.eap.iter()).zip(r2.eap.iter()) {
        assert_eq!((a.ini, a.fim), (b.ini, b.fim), "datas de {}", it.codigo);
    }
}

/// Arrastar a barra: início vira restrição, fim vira duração.
#[test]
fn arrastar_barra_no_gantt() {
    let mut p = modelos::exemplo_elevador();
    let r = calcular(&p, hoje());
    let i = p.eap.iter().position(|c| c.codigo == "E04.01").unwrap();
    let e = &r.eap[i];
    let novo = NaiveDate::from_ymd_opt(2027, 3, 1).unwrap();
    assert!(p.ajustar_tarefa("E04.01", Some(novo), None, e.ini));
    let r2 = calcular(&p, hoje());
    let e2 = &r2.eap[i];
    assert_eq!(e2.ini, Some(novo));
    // esticar até 12/03 → 10 dias úteis
    assert!(p.ajustar_tarefa("E04.01", None, NaiveDate::from_ymd_opt(2027, 3, 12), e2.ini));
    let r3 = calcular(&p, hoje());
    let e3 = &r3.eap[i];
    assert_eq!(e3.fim, NaiveDate::from_ymd_opt(2027, 3, 12));
    // etapa com sub-etapas não é arrastável
    assert!(!p.ajustar_tarefa("E04", Some(novo), None, None));
    // uso de recursos: há demanda em alguma semana
    assert!(r3.uso_recursos.iter().any(|u| u.demanda.iter().sum::<f64>() > 0.0));
}

/// Nivelar recursos diminui as semanas superalocadas e "Limpar" volta ao plano original.
#[test]
fn nivelamento_de_recursos() {
    use custos_core::nivelamento;
    let mut p = modelos::exemplo_elevador();
    let antes = calcular(&p, hoje());
    let super_antes: usize = antes.uso_recursos.iter().map(|u| u.semanas_superalocadas).sum();
    let res = nivelamento::nivelar(&mut p, hoje());
    let depois = calcular(&p, hoje());
    let super_depois: usize = depois.uso_recursos.iter().map(|u| u.semanas_superalocadas).sum();
    println!("superalocadas {super_antes} -> {super_depois}; atrasadas {:?} ({} d); não cabem {:?}",
             res.atrasadas, res.dias, res.nao_cabem);
    println!("prazo {} -> {} d.u.", antes.resumo.prazo_du, depois.resumo.prazo_du);
    assert!(super_depois <= super_antes);
    assert!(!res.atrasadas.is_empty());
    assert!(depois.resumo.prazo_du >= antes.resumo.prazo_du);
    nivelamento::limpar(&mut p);
    let de_novo = calcular(&p, hoje());
    assert_eq!(de_novo.resumo.data_fim, antes.resumo.data_fim);
}

/// Tarefa manual ignora as predecessoras (e avisa); datas reais mandam no cronograma.
#[test]
fn manual_e_datas_reais() {
    let mut p = modelos::exemplo_elevador();
    let i = p.eap.iter().position(|e| e.codigo == "E03.02").unwrap();
    p.eap[i].manual = true;
    p.eap[i].inicio_manual = NaiveDate::from_ymd_opt(2027, 2, 1);
    let r = calcular(&p, hoje());
    assert_eq!(r.eap[i].ini, NaiveDate::from_ymd_opt(2027, 2, 1));
    assert!(r.eap[i].avisos.iter().any(|a| a.contains("manual")), "{:?}", r.eap[i].avisos);

    // E01.01 concluída mais cedo: termina em 08/01 e deixa de ser crítica
    let mut p = modelos::exemplo_elevador();
    let j = p.eap.iter().position(|e| e.codigo == "E01.01").unwrap();
    for s in p.servicos.iter_mut().filter(|s| s.sub == "E01.01") {
        s.status = "Concluído".into();
        s.pct = 1.0;
        s.inicio_real = NaiveDate::from_ymd_opt(2027, 1, 4);
        s.fim_real = NaiveDate::from_ymd_opt(2027, 1, 8);
    }
    let r = calcular(&p, NaiveDate::from_ymd_opt(2027, 1, 11).unwrap());
    assert_eq!(r.eap[j].fim, NaiveDate::from_ymd_opt(2027, 1, 8));
    assert!(!r.eap[j].critico);
    let k = p.eap.iter().position(|e| e.codigo == "E01.02").unwrap();
    assert_eq!(r.eap[k].ini, NaiveDate::from_ymd_opt(2027, 1, 11));
}
