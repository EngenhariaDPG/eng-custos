# Instruções para quem mexe no código (pessoas e agentes)

Projeto: **Eng Custos** — análise de custo e PCP de projetos de fabricação. Leia o `README.md` para o escopo.

## Regras gerais

- **Código sempre comentado e fácil de manter**: `//!` no topo de todo arquivo Rust, `///` em todo item público,
  comentário explicando o *porquê* nas partes não óbvias. Arquivos curtos e funções curtas.
- Toda fórmula ou critério de engenharia cita a norma ou a referência de onde veio.
- Cálculo fica no núcleo em Rust; a interface só mostra e edita.
- Tudo tem de poder ser feito manualmente pelo usuário; IA (quando houver) só sugere.
- Versão nova: a mesma em todos os `Cargo.toml`, no `tauri.conf.json` (se houver) e no `CHANGELOG.md`.
- Trabalho por etapa: um ramo e um pull request por etapa, com descrição clara do que mudou.
- Instalador novo vai na página do repositório (README), com o ícone do programa e prints das telas.
- Nunca entram no repositório: dados de cliente, texto ou PDF de normas (só a referência e os parâmetros),
  chaves, senhas ou tokens.
