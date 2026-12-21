//! Gera o "Estado" do projeto de exemplo em JSON (usado para testar a interface fora do Tauri)
//! e grava o arquivo de exemplo .engcusto.
//! Uso: cargo run -p custos-core --example exportar_estado -- saida.json exemplo.engcusto
use custos_core::{arquivo, calcular, modelos};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let p = modelos::exemplo_elevador();
    let r = calcular(&p, chrono::NaiveDate::from_ymd_opt(2026, 12, 12).unwrap());
    let estado = serde_json::json!({
        "caminho": "C:/Projetos/Exemplo elevador.engcusto",
        "projeto": p, "resultado": r, "pode_desfazer": true, "pode_refazer": false
    });
    std::fs::write(&args[1], serde_json::to_string(&estado).unwrap()).unwrap();
    if let Some(a) = args.get(2) {
        let _ = std::fs::remove_file(a);
        arquivo::gravar(std::path::Path::new(a), &p).unwrap();
    }
}
