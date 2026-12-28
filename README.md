<p align="center"><img src="docs/icone.png" width="96" alt="Ícone do Eng Custos"></p>

# Eng Custos

Programa desktop para **analisar custo e PCP de projetos de fabricação**, nascido da planilha-modelo de custos
da DPG Engenharia. Cobre **estimativa de custos, mão de obra, prazos, tarefas e pré-requisitos, ferramentas,
qualificações e EPIs, planejado x realizado** e o **cronograma completo do Eng Project** (estilo MS Project:
vínculos TI/II/TT/IT, restrições, caminho crítico, Gantt interativo, diagrama de rede, uso de recursos,
calendário e XML do MS Project).

Cada projeto é **um arquivo `.engcusto`** (SQLite). Para comparar dois projetos, abra os dois arquivos lado a lado
(não há cenários comparativos dentro do mesmo arquivo).

## Download

**Versão 1.3.0** — [instalador para Windows](https://raw.githubusercontent.com/EngenhariaDPG/eng-custos/instaladores/EngCustos-setup.exe)
(`EngCustos-setup.exe`, ~3 MB, instala só para o usuário, sem precisar de administrador). Também na
[página de Releases](https://github.com/EngenhariaDPG/eng-custos/releases/latest) e no **Eng Launcher**, que avisa
das versões novas sozinho.

Publicar uma versão nova: gerar o instalador (abaixo) e rodar
`scripts/publicar-instalador.sh "target/x86_64-pc-windows-gnu/release/bundle/nsis/Eng Custos_<versão>_x64-setup.exe"`.
O ramo `instaladores` recebe o instalador e o `versoes.json`; em até 30 minutos o Eng Launcher mostra "Atualizar".

> O instalador ainda não é assinado digitalmente: o Windows mostra "O Windows protegeu o computador".
> Clique em **Mais informações → Executar assim mesmo**. Requer o WebView2 (já vem no Windows 10/11 atualizado).

Histórico de versões: [CHANGELOG.md](CHANGELOG.md).

## Telas

| | |
|---|---|
| ![Painel](docs/telas/painel.png) **Painel** | ![EAP e cronograma](docs/telas/eap.png) **EAP e cronograma** |
| ![Gantt](docs/telas/gantt.png) **Gantt interativo** | ![Diagrama de rede](docs/telas/rede.png) **Diagrama de rede** |
| ![Uso de recursos](docs/telas/uso-de-recursos.png) **Uso de recursos** | ![Gantt nivelado](docs/telas/gantt-nivelado.png) **Gantt depois de nivelar recursos** |
| ![Calendário](docs/telas/calendario.png) **Calendário** | |
| ![Serviços](docs/telas/servicos.png) **Serviços e composições** | ![Tarefas](docs/telas/tarefas.png) **Tarefas** |
| ![Ferramentas](docs/telas/ferramentas.png) **Ferramentas** | ![Planejado x realizado](docs/telas/planejado-x-realizado.png) **Planejado x realizado** |
| ![Relatórios](docs/telas/relatorios.png) **Relatórios** | |

## Estrutura do projeto

```
ETAPA (E01) > SUB-ETAPA (E01.01) > SERVIÇO (S0101) > INSUMOS
                                                     ├─ Material      (Cadastros > Materiais)
                                                     ├─ Consumível    (Cadastros > Consumíveis)
                                                     ├─ Mão de obra   (Cadastros > Mão de obra: CLT ou PJ)
                                                     ├─ Equipamento   (Cadastros > Equipamentos: própria ou locada)
                                                     └─ Terceiro      (Cadastros > Serviços de terceiros)
```

## O que cada tela faz

| Tela | O que faz |
|---|---|
| Painel | 8 indicadores e 12 gráficos (natureza, composição, etapa, Gantt, profissional, equipamento, categoria, top 10, semanal, curva S, HH, área acumulada) |
| EAP e cronograma | Etapas e sub-etapas, predecessoras no formato do MS Project, duração (0 = marco), restrição, data-limite, datas, folgas, caminho crítico, custos, HH e Gantt |
| Serviços e composições | Árvore da EAP · serviços da sub-etapa · insumos do serviço (coeficiente por unidade, aceita expressão) · lançamentos diretos |
| Cadastros | Materiais, consumíveis, mão de obra, equipamentos e terceiros, com consumo e valor no projeto |
| Equipe e máquinas | Pessoas necessárias, HH por função e horas por equipamento em cada etapa |
| Compras | O que comprar/contratar, quanto, quando é necessário e até quando pedir (lead time) |
| Resumo e preço | Custo direto, indiretos, contingência, custo em lote, preço sugerido e lucro |
| Premissas | Datas, encargos, energia, indiretos, impostos, margem, lote e parâmetros do projeto |
| **Cronograma** | |
| Gantt | Tabela + gráfico (zoom dia/semana/mês). Nivelar/limpar nivelamento; tarefas manuais em verde-azulado. Arrastar a barra muda o início; arrastar a ponta muda a duração. Setas de vínculo, caminho crítico, folga, linha de base, marcos, data-limite, hoje. Ctrl+clique e “Vincular” liga tarefas em sequência |
| Diagrama de rede | Caixas PERT com início/término mais cedo e mais tarde, duração e folga; caminho crítico em vermelho |
| Uso de recursos | HH de cada função por semana × capacidade das pessoas cadastradas; superalocação em vermelho |
| Calendário | Dias da semana trabalhados (ex.: incluir sábado), feriados/recessos e dias extras trabalhados; clique no mês para alternar |
| Relatórios | Resumo, críticas, atrasadas/bloqueadas, próximas 2 semanas, custo por etapa, recursos e compras — imprimir ou salvar em PDF |
| **Execução** | |
| Tarefas | Cada serviço é uma tarefa: quadro (Bloqueado · Liberado · Em andamento · Pausado · Concluído) ou tabela; responsável, % concluído, datas reais, pendências |
| Pré-requisitos | Todas as pendências que bloqueiam tarefas (manuais e automáticas) e o cadastro de pré-requisitos (documento, aprovação, liberação de área…) |
| Ferramentas | Cadastro com quantidade disponível e calibração; mapa semanal de demanda com as semanas em falta |
| Pessoas, qualificações e EPIs | Equipe (função = custo-hora), qualificações de cada pessoa com validade, matriz de qualificações, catálogos de NRs e EPIs |
| Apontamentos | Horas, horas-máquina, materiais e despesas reais por serviço (valor automático pelo cadastro) |
| Planejado x realizado | Linha de base, % físico, VP, VA, CR, IDC, IDP, estimativa no término, desvio de prazo e curva S planejado x real |
| Avisos | Códigos inexistentes, expressões inválidas, ciclos de predecessoras |

### Quando uma tarefa fica bloqueada

O app bloqueia automaticamente um serviço que ainda não começou quando existe:

1. pré-requisito cadastrado não atendido;
2. material usado nas composições ainda não recebido (marcar em Compras);
3. serviço de terceiro ainda não contratado (marcar em Compras);
4. predecessora da sub-etapa com serviços não concluídos;
5. menos pessoas com a qualificação exigida (válida até o fim do serviço) do que o necessário;
6. ferramenta com mais unidades em uso na mesma semana do que a empresa tem, ou calibração vencendo antes do fim.

Sem pendências, o serviço aparece como **Liberado**.

Recursos gerais: salvamento automático a cada alteração, desfazer/refazer (Ctrl+Z / Ctrl+Y, 100 passos),
renomear um código atualiza todas as referências (etapa renomeada leva junto as sub-etapas), duplicar, mover,
excluir várias linhas (Ctrl+clique), abrir `.engcusto` com duplo clique, lista de recentes.

### Cronograma (o que veio do Eng Project)

- **Predecessoras** como no MS Project: `E03.01; E04.01II+2; E05TT-1`. Tipos TI (término-início, padrão),
  II (início-início), TT (término-término) e IT (início-término); `+n`/`-n` = atraso/adiantamento em dias úteis.
  Aceita também FS/SS/FF/SF. Uma etapa como predecessora vale para todas as suas sub-etapas.
- **Restrições:** O mais cedo possível · Não iniciar antes de · Iniciar em · Terminar em · Não terminar depois de.
- **Data-limite:** não muda o cálculo, mas avisa quando o término passa dela.
- **Marco:** duração 0 (losango no Gantt).
- **Caminho crítico e folgas** pelo método CPM (ida e volta), com folga total e livre por tarefa.
- **Agendamento manual:** marque "Manual" e informe o "Início manual"; a tarefa ignora vínculos e restrições (avisa se
  começar antes do que as predecessoras permitem).
- **Datas reais:** o início/término real dos serviços (tela Tarefas) mandam no cronograma; o restante de uma tarefa em
  andamento é reprogramado a partir de hoje; tarefa concluída sai do caminho crítico.
- **Nivelar recursos:** atrasa tarefas até a mão de obra caber nas pessoas cadastradas de cada função (heurística serial
  por início mais cedo e menor folga, dia a dia). O atraso fica na coluna "Atraso nivel." e "Limpar nivelamento" desfaz.
- **MS Project (XML):** *Exportar XML…* gera o arquivo MSPDI com tarefas, vínculos, restrições, data-limite,
  calendário, linha de base, recursos (funções com custo-hora) e atribuições (HH). *Novo > Importar do MS Project*
  cria um projeto a partir de um XML do MS Project, Eng Project ou ProjectLibre (nível 1 = etapa, demais = sub-etapas,
  um serviço por tarefa com as horas dos recursos como mão de obra). Exportar e importar de volta dá o mesmo cronograma.

Diferenças em relação à planilha: a predecessora pode estar **em qualquer posição** da lista (ciclos são
detectados e avisados), não há limite de linhas e os gráficos mostram só o que existe.

## Gerar o instalador no Windows

Pré-requisitos (uma vez só):

1. **Rust** — <https://rustup.rs> (aceite o padrão `x86_64-pc-windows-msvc`; o instalador oferece as
   *Build Tools* do Visual Studio com o "Desenvolvimento para desktop com C++").
2. **Node.js 20 ou mais novo** — <https://nodejs.org>.
3. WebView2 — já vem no Windows 10/11.

Na pasta do projeto:

```powershell
npm install
npm run tauri build
```

O instalador sai em `target\release\bundle\nsis\Eng Custos_<versão>_x64-setup.exe`
(instala para o usuário atual, em português, e associa a extensão `.engcusto`).

Para desenvolver com recarga automática da interface: `npm run tauri dev`.

Compilação cruzada a partir do Linux (como foi gerado o instalador publicado): `rustup target add x86_64-pc-windows-gnu`,
`apt install mingw-w64 nsis` e `npx tauri build --target x86_64-pc-windows-gnu --bundles nsis` (o linker já está em `.cargo/config.toml`).

## Testes

```bash
cargo test -p custos-core
```

Os testes conferem o motor contra a planilha `Modelo_Custo_PCP_Exemplo_Elevador.xlsx`
(custo total R$ 324.044,16, preço R$ 462.920,22, 82 dias úteis, conclusão 03/05/2027, pico de 6 pessoas),
o cronograma, a gravação/leitura do arquivo, a renomeação em cascata e a detecção de ciclos.

## Estrutura do código

```
crates/custos-core/          núcleo sem interface (pode ser usado por outros apps da suíte Eng)
  src/modelo.rs              structs do projeto (EAP, serviços, composições, cadastros, premissas)
  src/expr.rs                expressões com parâmetros (N_Torre*87.5, "1,5", "=AlturaTorre+15")
  src/datas.rs               calendário: dias da semana, feriados, dias extras, linha do tempo em dias úteis
  src/cronograma.rs          vínculos (TI/II/TT/IT), restrições, CPM, folgas e caminho crítico
  src/mspdi.rs               exportar/importar XML do MS Project
  src/nivelamento.rs         nivelamento de recursos (atraso por tarefa até caber na capacidade)
  src/calc.rs                motor de cálculo: projeto -> resultado (custos, cronograma, equipe, compras, semanas)
  src/arquivo.rs             arquivo .engcusto (SQLite, tabelas geradas a partir das structs)
  src/edicao.rs              incluir/alterar/excluir/mover/duplicar com renomeação em cascata
  src/execucao.rs            tarefas, pendências, ferramentas, qualificações, apontamentos, valor agregado
  src/modelos.rs             projetos iniciais (em branco e exemplo do elevador)
  dados/exemplo_elevador.json
  tests/exemplo.rs           testes contra a planilha, caminho crítico, XML ida e volta, arraste no Gantt
  tests/execucao.rs          testes de pendências, conflito de ferramentas, qualificações e valor agregado
src-tauri/                   app desktop: comandos, documento aberto, desfazer/refazer, recentes
src/                         interface Svelte 5
  lib/estado.svelte.js       estado da interface e chamadas ao backend
  lib/Grade.svelte           grade editável genérica (todas as tabelas usam)
  lib/graficos/              gráficos SVG (barras, pizza/rosca, semanal, Gantt)
  lib/cronograma.js          leitura de vínculos, calendário e linhas do cronograma para as telas
  telas/                     uma tela por arquivo
```

### Como evoluir

- **Novo campo num cadastro:** acrescente o campo na struct em `modelo.rs` (com `Default`) e a coluna na
  tela. O arquivo ganha a coluna sozinho ao abrir/gravar (arquivos antigos continuam abrindo).
- **Nova conta:** acrescente no `calc.rs` e no struct de resultado; a interface recebe tudo em `resultado`.
- **Nova tela:** crie `src/telas/Nome.svelte` e registre na lista `TELAS` de `App.svelte`.
- **Cor de destaque:** variável `--destaque` em `src/app.css`.

### Formato do arquivo `.engcusto`

Banco SQLite com as tabelas `meta`, `config`, `parametros`, `feriados`, `eap`, `servicos`, `composicoes`,
`materiais`, `consumiveis`, `mao_obra`, `equipamentos`, `terceiros`, `ferramentas`, `qualificacoes`, `epis`,
`pessoas`, `pessoa_qualificacoes`, `requisitos`, `pre_requisitos`, `apontamentos` e `linha_base`.
Arquivos das versões 1.0, 1.1 e 1.2 abrem normalmente na 1.3 (as tabelas novas começam vazias; as antigas colunas
Pred. 1–3 e defasagem são convertidas para o texto de predecessoras). Pode ser lido por qualquer ferramenta
de SQLite (DB Browser, Python, Power BI via ODBC). A gravação é transacional: ou grava tudo, ou nada muda.

## Próximas versões (ideias já levantadas)

- Exportar para Excel (gerar a planilha-modelo a partir do projeto)
- Importar a planilha `.xlsx` atual
- Comparar dois projetos lado a lado
- Abrir arquivos `.engp` do Eng Project antigo (o formato não está documentado; hoje a troca é pelo XML do MS Project)


## Tecnologia

- **Tauri 2 + Svelte 5** na interface, núcleo em **Rust** (`crates/custos-core`, sem dependência de interface).
- **Um arquivo por projeto**: `.engcusto` (banco SQLite).

## Licença

A definir.
