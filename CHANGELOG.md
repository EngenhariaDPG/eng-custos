# Histórico de versões

## 1.3.0 — 21/12/2026

O que faltava do **Eng Project** (as funções citadas na versão 2.21 do Eng: cronograma normal, nivelado,
manual, com restrições e com datas reais).

- **Nivelar recursos** (Gantt e Uso de recursos): atrasa tarefas até a mão de obra de cada função caber nas pessoas
  cadastradas; o atraso fica numa coluna própria e "Limpar nivelamento" volta ao plano. Tarefas manuais, já começadas
  ou com "Iniciar em"/"Terminar em" não são movidas; as que não cabem nem sozinhas são avisadas.
- **Agendamento manual** por tarefa (coluna "Manual" + "Início manual"), com aviso quando contraria as predecessoras;
  arrastar uma tarefa manual no Gantt muda o início manual.
- **Datas reais no cronograma**: início real dos serviços fixa o início; término real (todos os serviços concluídos)
  fixa o fim e tira a tarefa do caminho crítico; o que falta de uma tarefa em andamento é reprogramado a partir de hoje.
- XML do MS Project leva e traz também tarefa manual, atraso de nivelamento e datas reais.

## 1.2.0 — 21/12/2026

Integração do **Eng Project** (cronograma estilo MS Project) ao Eng Custos.

- Predecessoras no formato do MS Project (`E03.01; E04.01II+2; E05TT-1`): vínculos TI, II, TT e IT com atraso em dias úteis
  (aceita também FS/SS/FF/SF). Etapa como predecessora vale para todas as suas sub-etapas.
- Restrições de data (as 5 do MS Project), data-limite e marcos (duração 0).
- Cálculo CPM: folga total, folga livre e caminho crítico.
- Calendário: dias da semana trabalhados configuráveis, feriados/recessos e dias extras trabalhados.
- Telas novas: Gantt interativo (arrastar e esticar barras, vincular, zoom, linha de base), Diagrama de rede,
  Uso de recursos (HH × capacidade por semana), Calendário e Relatórios para imprimir/PDF.
- Exportar e importar XML do MS Project (MSPDI) — compatível com MS Project, Eng Project e ProjectLibre.
- Arquivos 1.0 e 1.1 abrem normalmente (Pred. 1–3 e defasagem são convertidos).

## 1.1.0 — 12/12/2026

Execução da obra/fabricação.

- Tarefas (cada serviço é uma tarefa) com status, responsável, % concluído e datas reais; bloqueio automático por pendências.
- Pré-requisitos, ferramentas (demanda semanal e calibração), pessoas, qualificações com validade e EPIs.
- Apontamentos de horas, materiais e despesas; linha de base e valor agregado (VP, VA, CR, IDC, IDP, ENT); curva S.

## 1.0.0 — dezembro de 2026

Primeira versão do app, a partir da planilha-modelo de custo e PCP.

- Etapas > sub-etapas > serviços > insumos (material, consumível, mão de obra, equipamento, terceiro), com expressões e parâmetros.
- Cronograma em dias úteis, equipe e máquinas, compras com lead time, resumo e preço de venda, painel com gráficos.
- Arquivo `.engcusto` (SQLite) com salvamento automático e desfazer/refazer.
