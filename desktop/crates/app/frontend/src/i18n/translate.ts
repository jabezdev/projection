export type Vars = Record<string, string | number | null | undefined>;
export type Entry = string | [string, string];
export type Catalog = Record<string, Entry>;

let catalog: Catalog = {};
let plurals = new Intl.PluralRules('en');

export function installCatalog(next: Catalog, locale: string) {
  catalog = next;
  plurals = new Intl.PluralRules(locale);
}

const fill = (text: string, vars?: Vars) => vars ? text.replace(/\{(\w+)\}/g, (whole, name: string) => name in vars ? String(vars[name] ?? '') : whole) : text;

const single = (text: string): string => {
  const entry = catalog[text];
  return typeof entry === 'string' ? entry : text;
};

export const t = (text: string, vars?: Vars) => fill(single(text), vars);

export const N_ = (text: string) => text;

export function tp(count: number, one: string, other: string, vars?: Vars) {
  const entry = catalog[other];
  const forms = Array.isArray(entry) ? entry : [one, other];
  const text = plurals.select(count) === 'one' ? forms[0] : forms[1];
  return fill(text, { n: count, ...vars });
}
