//! Projetos iniciais oferecidos em "Novo projeto".

use crate::modelo::*;

/// Exemplo completo: elevador de cremalheira 1.500 kg, kit de 30 m (o mesmo da planilha).
pub fn exemplo_elevador() -> Projeto {
    let mut p: Projeto = serde_json::from_str(include_str!("../dados/exemplo_elevador.json"))
        .expect("exemplo embutido inválido");
    p.normalizar();
    p
}

/// Projeto em branco: premissas padrão, feriados, uma etapa, uma sub-etapa e um serviço,
/// mais os cadastros de mão de obra, equipamentos, qualificações e EPIs do exemplo como ponto de partida.
pub fn em_branco() -> Projeto {
    let ex = exemplo_elevador();
    Projeto {
        config: Config { nome: "Novo projeto".into(), ..ex.config.clone() },
        feriados: ex.feriados,
        eap: vec![
            ItemEap { id: 1, ordem: 1, codigo: "E01".into(), descricao: "Primeira etapa".into(), ..Default::default() },
            ItemEap { id: 2, ordem: 2, codigo: "E01.01".into(), descricao: "Primeira sub-etapa".into(), duracao: 5,
                      ..Default::default() },
        ],
        servicos: vec![Servico { id: 1, ordem: 1, codigo: "S0101".into(), sub: "E01.01".into(),
                                 descricao: "Primeiro serviço".into(), un: "un".into(), qtd: "1".into(),
                                 ..Default::default() }],
        mao_obra: ex.mao_obra,
        equipamentos: ex.equipamentos,
        // catálogos genéricos de segurança servem para qualquer projeto
        qualificacoes: ex.qualificacoes,
        epis: ex.epis,
        ..Default::default()
    }
}
