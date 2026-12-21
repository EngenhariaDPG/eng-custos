//! # custos-core
//!
//! Núcleo do **Eng Custos**: modelo de dados, arquivo de projeto e motor de cálculo de custo e
//! PCP de projetos de fabricação. Não depende de interface gráfica — pode ser usado pelo app
//! Tauri, por testes ou por uma ferramenta de linha de comando.
//!
//! Módulos:
//! - [`modelo`]  — structs do projeto (EAP, serviços, composições, cadastros, premissas);
//! - [`expr`]    — expressões com parâmetros (`N_Torre*87.5`);
//! - [`datas`]   — dias úteis e feriados (WORKDAY/NETWORKDAYS);
//! - [`calc`]    — motor de cálculo ([`calcular`]);
//! - [`cronograma`] — vínculos TI/II/TT/IT, restrições, caminho crítico e folgas (estilo MS Project);
//! - [`arquivo`] — gravação e leitura do arquivo `.engcusto` (SQLite);
//! - [`edicao`]  — incluir/alterar/excluir/mover registros com renomeação em cascata;
//! - [`execucao`] — tarefas, pré-requisitos, ferramentas, qualificações e planejado x realizado;
//! - [`modelos`] — projetos iniciais (em branco e exemplo do elevador).

pub mod arquivo;
pub mod calc;
pub mod cronograma;
pub mod mspdi;
pub mod nivelamento;
pub mod datas;
pub mod edicao;
pub mod execucao;
pub mod expr;
pub mod modelo;
pub mod modelos;

pub use calc::{calcular, Resultado};
pub use edicao::Tabela;
pub use modelo::*;
