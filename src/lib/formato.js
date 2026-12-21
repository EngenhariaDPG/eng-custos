// Formatação e leitura de valores no padrão brasileiro (1.234,56 · 04/01/2027 · 25,0%).

const fmt = (casas) =>
  new Intl.NumberFormat("pt-BR", { minimumFractionDigits: casas, maximumFractionDigits: casas });
const cache = {};
const nf = (c) => (cache[c] ??= fmt(c));

/** Número com casas decimais fixas; zero vira "-" quando `traco` for verdadeiro. */
export function num(v, casas = 2, traco = false) {
  if (v === null || v === undefined || v === "" || Number.isNaN(v)) return "";
  if (traco && Math.abs(v) < 1e-9) return "-";
  return nf(casas).format(v);
}

export const moeda = (v, casas = 0) =>
  v === null || v === undefined ? "" : Math.abs(v) < 1e-9 ? "-" : "R$ " + nf(casas).format(v);

export const pct = (v, casas = 1) =>
  v === null || v === undefined ? "" : Math.abs(v) < 1e-12 ? "-" : nf(casas).format(v * 100) + "%";

/** "2027-01-04" -> "04/01/2027" */
export function data(iso) {
  if (!iso) return "";
  const [a, m, d] = String(iso).slice(0, 10).split("-");
  return `${d}/${m}/${a}`;
}

/** "2027-01-04" -> "04/01" */
export const dataCurta = (iso) => (iso ? data(iso).slice(0, 5) : "");

/** Lê número digitado em formato brasileiro ou internacional. Retorna undefined se inválido. */
export function lerNumero(texto) {
  let t = String(texto ?? "").trim().replace(/[R$\s%]/g, "");
  if (t === "" || t === "-") return 0;
  if (t.includes(",")) t = t.replace(/\./g, "").replace(",", ".");
  const v = Number(t);
  return Number.isFinite(v) ? v : undefined;
}

/** "04/01/2027" ou "2027-01-04" -> "2027-01-04". Retorna undefined se inválido. */
export function lerData(texto) {
  const t = String(texto ?? "").trim();
  let m = t.match(/^(\d{1,2})\/(\d{1,2})\/(\d{4})$/);
  if (m) return `${m[3]}-${m[2].padStart(2, "0")}-${m[1].padStart(2, "0")}`;
  m = t.match(/^(\d{4})-(\d{2})-(\d{2})$/);
  return m ? t : undefined;
}

/** Formata conforme o tipo da coluna da grade. */
export function formatar(v, tipo, casas) {
  switch (tipo) {
    case "moeda": return moeda(v, casas ?? 2);
    case "moeda0": return moeda(v, 0);
    case "numero": return num(v, casas ?? 2, true);
    case "inteiro": return num(v, 0, true);
    case "pct": return pct(v, casas ?? 1);
    case "data": return data(v);
    default: return v ?? "";
  }
}

/** Converte o texto digitado no valor a gravar, conforme o tipo. */
export function interpretar(texto, tipo) {
  switch (tipo) {
    case "moeda": case "moeda0": case "numero": return lerNumero(texto);
    case "inteiro": { const v = lerNumero(texto); return v === undefined ? undefined : Math.round(v); }
    case "pct": { const v = lerNumero(texto); return v === undefined ? undefined : v / 100; }
    case "data": return String(texto ?? "").trim() === "" ? null : lerData(texto);
    case "bool": return !!texto;
    default: return String(texto ?? "");
  }
}

/** Nome do arquivo a partir do caminho completo. */
export const nomeArquivo = (c) => String(c ?? "").split(/[\\/]/).pop();
