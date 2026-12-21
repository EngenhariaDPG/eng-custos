//! Ponto de entrada do executável Eng Custos: só chama `eng_custos_lib::run()` (o app fica em `lib.rs`).

// Evita a janela de console extra no Windows em release.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    eng_custos_lib::run()
}
