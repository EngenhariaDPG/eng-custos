//! Gera o "Estado" do projeto de exemplo em JSON (usado para testar a interface fora do Tauri)
//! e grava o arquivo de exemplo .engcusto.
//! Uso: cargo run -p custos-core --example exportar_estado -- saida.json [exemplo.engcusto] [--nivelado]
//! `--nivelado` aplica o nivelamento de recursos antes (para conferir a tela).
use custos_core::{arquivo, calcular, modelos};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut p = modelos::exemplo_elevador();
    let hoje = chrono::NaiveDate::from_ymd_opt(2026, 12, 12).unwrap();
    if args.iter().any(|a| a == "--nivelado") {
        custos_core::nivelamento::nivelar(&mut p, hoje);
    }
    let r = calcular(&p, hoje);
    let estado = serde_json::json!({
        "caminho": "C:/Projetos/Exemplo elevador.engcusto",
        "projeto": p, "resultado": r, "pode_desfazer": true, "pode_refazer": false
    });
    std::fs::write(&args[1], serde_json::to_string(&estado).unwrap()).unwrap();
    if let Some(a) = args.get(2).filter(|a| !a.starts_with("--")) {
        let _ = std::fs::remove_file(a);
        arquivo::gravar(std::path::Path::new(a), &p).unwrap();
    }
}
