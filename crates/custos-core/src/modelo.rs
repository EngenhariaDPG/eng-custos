//! Modelo de dados do projeto.
//!
//! A hierarquia é a mesma da planilha:
//! ETAPA (`E01`) > SUB-ETAPA (`E01.01`) > SERVIÇO (`S0101`) > INSUMOS (composição).
//!
//! O nível de um item da EAP é reconhecido pelo código: com ponto é sub-etapa, sem ponto é etapa.
//! As ligações entre tabelas são feitas pelo **código** (texto), como na planilha, para que o
//! usuário possa digitar e ler as referências. Renomear um código atualiza as referências
//! (ver [`crate::Projeto::renomear_codigo`]).
//!
//! Quantidades e coeficientes são **expressões** (texto) que podem usar os parâmetros do projeto,
//! por exemplo `N_Torre*87.5`. Ver [`crate::expr`].

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

/// Configuração geral do projeto (aba "Premissas" da planilha).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Config {
    pub nome: String,
    pub data_inicio: NaiveDate,
    /// Horas produtivas por dia por pessoa (44 h ÷ 5 = 8,8).
    pub horas_dia: f64,
    /// Encargos + benefícios sobre o salário CLT (0,72 = 72%).
    pub encargos: f64,
    /// Horas pagas por mês (divisor do custo-hora CLT).
    pub horas_mes: f64,
    /// Tarifa de energia (R$/kWh) usada no custo-hora das máquinas próprias.
    pub p_kwh: f64,
    /// Custos indiretos de fabricação sobre a mão de obra direta.
    pub cif_pct: f64,
    /// Contingência sobre o custo direto.
    pub conting: f64,
    /// Impostos sobre a venda (alíquota efetiva).
    pub impostos: f64,
    /// Margem líquida desejada.
    pub margem: f64,
    /// Unidades no lote (dilui os serviços não recorrentes).
    pub n_lote: f64,
    /// Data em que a linha de base (planejamento congelado) foi salva. `None` = sem linha de base.
    pub linha_base_em: Option<NaiveDate>,
    /// Dias trabalhados de segunda a domingo ("1111100" = segunda a sexta; "1111110" = segunda a sábado).
    pub dias_semana: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            nome: "Novo projeto".into(),
            data_inicio: NaiveDate::from_ymd_opt(2027, 1, 4).unwrap(),
            horas_dia: 8.8,
            encargos: 0.72,
            horas_mes: 220.0,
            p_kwh: 0.98,
            cif_pct: 0.25,
            conting: 0.04,
            impostos: 0.12,
            margem: 0.18,
            n_lote: 1.0,
            linha_base_em: None,
            dias_semana: "1111100".into(),
        }
    }
}

/// Parâmetro do projeto: variável com nome, usada nas expressões (ex.: `N_Torre = 20`).
/// O valor também é uma expressão e pode usar parâmetros declarados **antes** dele.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Parametro {
    pub id: i64,
    pub ordem: i64,
    pub nome: String,
    pub descricao: String,
    pub valor: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Feriado {
    pub id: i64,
    pub data: NaiveDate,
    pub descricao: String,
    /// Exceção trabalhada: o dia passa a ser útil (ex.: sábado de mutirão). Falso = folga/feriado.
    #[serde(default)]
    pub trabalha: bool,
}

/// Item da EAP: etapa (`E01`) ou sub-etapa (`E01.01`).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct ItemEap {
    pub id: i64,
    pub ordem: i64,
    pub codigo: String,
    pub descricao: String,
    /// Predecessoras no formato do MS Project, separadas por ";": `E03.01`, `E04.01II+2`, `E05TT-1`.
    /// Tipos: TI (término-início, padrão), II (início-início), TT (término-término), IT (início-término);
    /// `+n` = atraso e `-n` = antecipação, em dias úteis. Ver [`crate::cronograma`].
    pub predecessoras: String,
    /// Duração em dias úteis (usada em sub-etapas e em etapas sem sub-etapas). 0 = marco.
    pub duracao: i64,
    /// Restrição de data (ver [`RESTRICOES`]). Vazio = o mais cedo possível.
    pub restricao: String,
    pub restricao_data: Option<NaiveDate>,
    /// Data-limite: avisa (e reduz a folga) se a linha terminar depois dela.
    pub data_limite: Option<NaiveDate>,
    /// Agendamento manual (como no MS Project): a tarefa começa em `inicio_manual`, sem olhar as
    /// predecessoras nem as restrições. O app só avisa se ela começar antes do que os vínculos permitem.
    pub manual: bool,
    pub inicio_manual: Option<NaiveDate>,
    /// Atraso de nivelamento em dias úteis, somado ao início mais cedo. Preenchido pelo comando
    /// "Nivelar recursos" (ver [`crate::nivelamento`]) e zerado por "Limpar nivelamento".
    pub atraso_nivel: i64,
    // ---- formato antigo (até a 1.1): convertido para `predecessoras` ao abrir ----
    pub pred1: String,
    pub pred2: String,
    pub pred3: String,
    pub defasagem: i64,
}

/// Restrições de data aceitas (como no MS Project).
pub const RESTRICOES: [&str; 5] =
    ["O mais cedo possível", "Não iniciar antes de", "Iniciar em", "Terminar em", "Não terminar depois de"];

/// Serviço: pertence a uma sub-etapa (ou a uma etapa sem sub-etapas).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Servico {
    pub id: i64,
    pub ordem: i64,
    pub codigo: String,
    /// Código da sub-etapa (ou etapa) a que o serviço pertence.
    pub sub: String,
    pub descricao: String,
    pub un: String,
    /// Quantidade do serviço (expressão).
    pub qtd: String,
    /// Feito uma vez por projeto (projeto, gabaritos): diluído no lote.
    pub nao_recorrente: bool,
    /// Lançamentos diretos (R$), somados à composição.
    pub direto_mat: f64,
    pub direto_con: f64,
    pub direto_mo: f64,
    pub direto_eq: f64,
    pub direto_ter: f64,
    pub obs: String,
    // ---- execução (o serviço é a tarefa) ----
    /// Código da pessoa responsável (aba Pessoas) ou nome livre.
    pub responsavel: String,
    /// "Não iniciado", "Em andamento", "Pausado" ou "Concluído".
    pub status: String,
    /// Percentual concluído (0 a 1).
    pub pct: f64,
    pub inicio_real: Option<NaiveDate>,
    pub fim_real: Option<NaiveDate>,
}

/// Status que o usuário pode escolher para um serviço/tarefa.
pub const STATUS: [&str; 4] = ["Não iniciado", "Em andamento", "Pausado", "Concluído"];

/// Tipo de insumo de uma composição.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Tipo {
    #[default]
    #[serde(rename = "Material")]
    Material,
    #[serde(rename = "Consumível")]
    Consumivel,
    #[serde(rename = "Mão de obra")]
    MaoObra,
    #[serde(rename = "Equipamento")]
    Equipamento,
    #[serde(rename = "Terceiro")]
    Terceiro,
}

impl Tipo {
    pub const TODOS: [Tipo; 5] = [Tipo::Material, Tipo::Consumivel, Tipo::MaoObra, Tipo::Equipamento, Tipo::Terceiro];

    pub fn nome(self) -> &'static str {
        match self {
            Tipo::Material => "Material",
            Tipo::Consumivel => "Consumível",
            Tipo::MaoObra => "Mão de obra",
            Tipo::Equipamento => "Equipamento",
            Tipo::Terceiro => "Terceiro",
        }
    }
}

/// Linha de composição: quanto de um insumo vai por unidade do serviço.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Composicao {
    pub id: i64,
    pub ordem: i64,
    pub servico: String,
    pub tipo: Tipo,
    pub insumo: String,
    /// Coeficiente por unidade do serviço (expressão).
    pub coef: String,
    pub obs: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Material {
    pub id: i64,
    pub ordem: i64,
    pub codigo: String,
    pub descricao: String,
    pub un: String,
    pub categoria: String,
    pub especificacao: String,
    /// Peso unitário em kg (para itens em kg use 1).
    pub peso_unit: f64,
    pub preco: f64,
    /// Prazo de entrega em dias úteis.
    pub lead: i64,
    pub critico: bool,
    pub obs: String,
    /// Acompanhamento da compra.
    pub pedido_em: Option<NaiveDate>,
    pub recebido: bool,
    pub recebido_em: Option<NaiveDate>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Consumivel {
    pub id: i64,
    pub ordem: i64,
    pub codigo: String,
    pub descricao: String,
    pub un: String,
    pub preco: f64,
    pub obs: String,
}

/// Função de mão de obra. CLT: `valor` é o salário mensal; PJ: `valor` é o valor-hora.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct MaoObra {
    pub id: i64,
    pub ordem: i64,
    pub codigo: String,
    pub funcao: String,
    pub regime: String,
    pub valor: f64,
    pub obs: String,
}

/// Equipamento. Próprio: custo-hora calculado. Locado ou valor fixo: `valor_hora` > 0 tem prioridade.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Equipamento {
    pub id: i64,
    pub ordem: i64,
    pub codigo: String,
    pub nome: String,
    pub propriedade: String,
    pub aquisicao: f64,
    pub vida_h: f64,
    pub residual: f64,
    pub kw: f64,
    pub fator: f64,
    pub manut: f64,
    pub valor_hora: f64,
    pub obs: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Terceiro {
    pub id: i64,
    pub ordem: i64,
    pub codigo: String,
    pub servico: String,
    pub un: String,
    pub preco: f64,
    pub lead: i64,
    pub obs: String,
    pub contratado: bool,
    pub contratado_em: Option<NaiveDate>,
}

// ---------------------------------------------------------------------------------------------
// Recursos de execução: ferramentas, qualificações, EPIs e pessoas
// ---------------------------------------------------------------------------------------------

/// Ferramenta, instrumento de medição, dispositivo ou acessório de içamento (não entra no custo;
/// para custear, cadastre também como equipamento).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Ferramenta {
    pub id: i64,
    pub ordem: i64,
    pub codigo: String,
    pub descricao: String,
    /// Ferramenta manual, Ferramenta elétrica, Instrumento de medição, Dispositivo/gabarito, Içamento, Outro.
    pub tipo: String,
    /// Unidades disponíveis na empresa.
    pub quantidade: i64,
    /// Validade da calibração (instrumentos). `None` = não se aplica.
    pub calibracao_ate: Option<NaiveDate>,
    pub obs: String,
}

pub const TIPOS_FERRAMENTA: [&str; 6] =
    ["Ferramenta manual", "Ferramenta elétrica", "Instrumento de medição", "Dispositivo/gabarito", "Içamento", "Outro"];

/// Qualificação ou treinamento exigido (NR-10, NR-35, soldador qualificado…).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Qualificacao {
    pub id: i64,
    pub ordem: i64,
    pub codigo: String,
    pub descricao: String,
    /// Validade típica em meses (informativa; a validade real fica em cada pessoa).
    pub validade_meses: i64,
    pub obs: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Epi {
    pub id: i64,
    pub ordem: i64,
    pub codigo: String,
    pub descricao: String,
    /// Certificado de Aprovação (CA).
    pub ca: String,
    pub obs: String,
}

/// Pessoa da equipe (própria ou terceirizada).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Pessoa {
    pub id: i64,
    pub ordem: i64,
    pub codigo: String,
    pub nome: String,
    /// Código da função (cadastro de mão de obra): define o custo-hora nos apontamentos.
    pub funcao: String,
    pub contato: String,
    pub obs: String,
}

/// Qualificação que uma pessoa possui, com validade.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct PessoaQualificacao {
    pub id: i64,
    pub ordem: i64,
    pub pessoa: String,
    pub qualificacao: String,
    /// `None` = sem vencimento.
    pub valido_ate: Option<NaiveDate>,
    pub obs: String,
}

/// O que um serviço exige além dos insumos de custo.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TipoRequisito {
    #[default]
    #[serde(rename = "Ferramenta")]
    Ferramenta,
    #[serde(rename = "Qualificação")]
    Qualificacao,
    #[serde(rename = "EPI")]
    Epi,
}

/// Ferramenta, qualificação ou EPI exigido por um serviço.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Requisito {
    pub id: i64,
    pub ordem: i64,
    pub servico: String,
    pub tipo: TipoRequisito,
    pub codigo: String,
    /// Ferramenta: unidades usadas ao mesmo tempo. EPI: unidades por pessoa. Qualificação: pessoas qualificadas necessárias.
    pub quantidade: f64,
    pub obs: String,
}

/// Pré-requisito manual de um serviço (documento, aprovação, liberação de área…).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct PreRequisito {
    pub id: i64,
    pub ordem: i64,
    pub servico: String,
    /// Documento, Aprovação, Liberação de área, Material, Informação, Outro.
    pub tipo: String,
    pub descricao: String,
    pub responsavel: String,
    /// Prazo para atender. `None` = até o início planejado do serviço.
    pub prazo: Option<NaiveDate>,
    pub atendido: bool,
    pub atendido_em: Option<NaiveDate>,
    pub obs: String,
}

pub const TIPOS_PRE_REQUISITO: [&str; 6] =
    ["Documento", "Aprovação", "Liberação de área", "Material", "Informação", "Outro"];

/// Apontamento de realizado: horas, materiais e despesas lançados num serviço.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Apontamento {
    pub id: i64,
    pub ordem: i64,
    pub data: Option<NaiveDate>,
    pub servico: String,
    pub tipo: Tipo,
    /// Pessoa (mão de obra), equipamento, material, consumível ou terceiro — define o preço automático.
    pub recurso: String,
    pub descricao: String,
    /// Horas (mão de obra/equipamento) ou quantidade (material/consumível/terceiro).
    pub quantidade: f64,
    /// Valor digitado (R$). Zero = calculado pela quantidade × preço do recurso.
    pub valor: f64,
    pub obs: String,
}

/// Linha de base: planejamento congelado de uma linha da EAP ou de um serviço.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct LinhaBase {
    pub id: i64,
    pub ordem: i64,
    /// "EAP" ou "Serviço".
    pub nivel: String,
    pub codigo: String,
    pub ini: Option<NaiveDate>,
    pub fim: Option<NaiveDate>,
    pub custo: f64,
    pub hh: f64,
}

/// Projeto completo (conteúdo de um arquivo `.engcusto`).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Projeto {
    pub config: Config,
    pub parametros: Vec<Parametro>,
    pub feriados: Vec<Feriado>,
    pub eap: Vec<ItemEap>,
    pub servicos: Vec<Servico>,
    pub composicoes: Vec<Composicao>,
    pub materiais: Vec<Material>,
    pub consumiveis: Vec<Consumivel>,
    pub mao_obra: Vec<MaoObra>,
    pub equipamentos: Vec<Equipamento>,
    pub terceiros: Vec<Terceiro>,
    // ---- execução ----
    pub ferramentas: Vec<Ferramenta>,
    pub qualificacoes: Vec<Qualificacao>,
    pub epis: Vec<Epi>,
    pub pessoas: Vec<Pessoa>,
    pub pessoa_qualificacoes: Vec<PessoaQualificacao>,
    pub requisitos: Vec<Requisito>,
    pub pre_requisitos: Vec<PreRequisito>,
    pub apontamentos: Vec<Apontamento>,
    pub linha_base: Vec<LinhaBase>,
}

/// Categorias padrão de material (o usuário pode digitar outras).
pub const CATEGORIAS: [&str; 6] = ["Aço", "Comprado", "Elétrico", "Fixação", "Ferramental", "Outros"];

/// Diz se um código da EAP é de sub-etapa (tem ponto).
pub fn eh_sub(codigo: &str) -> bool {
    codigo.contains('.')
}

/// Etapa-mãe de um código (`E05.02` -> `E05`; `E05` -> `E05`).
pub fn etapa_de(codigo: &str) -> &str {
    codigo.split('.').next().unwrap_or(codigo)
}
