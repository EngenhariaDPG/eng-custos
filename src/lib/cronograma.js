// Funções de apoio às telas de cronograma (Gantt, rede, calendário, recursos).
// O cálculo de verdade (CPM, folgas, caminho crítico) é feito no Rust; aqui só lemos e desenhamos.

export const DIA = 86400000;

/** "AAAA-MM-DD" -> milissegundos (meia-noite local). */
export const ms = (iso) => new Date(iso + "T00:00:00").getTime();

/** milissegundos -> "AAAA-MM-DD" */
export function iso(t) {
  const d = new Date(t);
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
}

/** Soma dias corridos a uma data ISO. */
export const somaDias = (d, n) => iso(ms(d) + n * DIA + 3600000); // +1 h evita erro no horário de verão

/**
 * Lê o texto de predecessoras no formato do MS Project:
 * "E03.01; E04.01II+2; E05TT-1" -> [{ codigo, tipo: "TI"|"II"|"TT"|"IT", lag }]
 */
export function lerVinculos(texto) {
  const ingles = { FS: "TI", SS: "II", FF: "TT", SF: "IT" };
  return String(texto ?? "")
    .split(/[;,]/)
    .map((p) => p.trim().toUpperCase())
    .filter(Boolean)
    .map((p) => {
      const m = p.match(/^(.+?)(TI|II|TT|IT|FS|SS|FF|SF)?\s*([+-]\s*\d+)?\s*(D|DU|DIAS)?$/);
      if (!m) return { codigo: p, tipo: "TI", lag: 0 };
      return { codigo: m[1].trim(), tipo: ingles[m[2]] ?? m[2] ?? "TI", lag: m[3] ? Number(m[3].replace(/\s/g, "")) : 0 };
    });
}

/** Calendário do projeto: dias da semana trabalhados + exceções. */
export function calendario(projeto) {
  const mascara = String(projeto.config.dias_semana || "1111100");
  const folgas = new Set(projeto.feriados.filter((f) => !f.trabalha).map((f) => f.data));
  const extras = new Set(projeto.feriados.filter((f) => f.trabalha).map((f) => f.data));
  return {
    /** true se a data ISO é dia útil */
    util(d) {
      if (extras.has(d)) return true;
      if (folgas.has(d)) return false;
      const dow = (new Date(d + "T00:00:00").getDay() + 6) % 7; // 0 = segunda
      return mascara[dow] === "1";
    },
    feriado: (d) => folgas.has(d),
    extra: (d) => extras.has(d),
  };
}

/** Linhas do cronograma prontas para desenhar (EAP + resultado + linha de base). */
export function linhasDoCronograma(projeto, resultado) {
  const base = new Map(projeto.linha_base.filter((b) => b.nivel === "EAP").map((b) => [b.codigo, b]));
  const temSub = new Set(projeto.eap.filter((e) => e.codigo.includes(".")).map((e) => e.codigo.split(".")[0]));
  return projeto.eap
    .map((e, i) => ({ e, c: resultado.eap[i] ?? {} }))
    .filter(({ e }) => e.codigo)
    .map(({ e, c }) => ({
      id: e.id,
      codigo: e.codigo,
      nome: e.descricao,
      sub: e.codigo.includes("."),
      resumo: !e.codigo.includes(".") && temSub.has(e.codigo),
      etapa: e.codigo.split(".")[0],
      registro: e,
      ini: c.ini, fim: c.fim, iniTarde: c.ini_tarde, fimTarde: c.fim_tarde,
      dias: c.marco ? 0 : c.dias_uteis,
      folga: c.folga_total, folgaLivre: c.folga_livre,
      critico: c.critico, marco: c.marco, concluido: c.concluido ?? 0,
      custo: c.total, hh: c.hh, avisos: c.avisos ?? [],
      vinculos: lerVinculos(e.predecessoras),
      base: base.get(e.codigo) ?? null,
    }));
}

const MESES = ["jan", "fev", "mar", "abr", "mai", "jun", "jul", "ago", "set", "out", "nov", "dez"];
export const nomeMes = (t) => { const d = new Date(t); return `${MESES[d.getMonth()]}/${String(d.getFullYear()).slice(2)}`; };
