export type Fractions = [number, number];

export const DIVIDERS = 10;
export const MIN_COLUMN = 140;
export const DEFAULT: Fractions = [1 / 3, 1 / 3];
const STORAGE_KEY = 'palto.operator-columns.maximized';

export function loadSaved(): Fractions | null {
  try {
    const value = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? 'null');
    return Array.isArray(value) && value.length === 2 && value.every(n => typeof n === 'number' && n > 0) && value[0] + value[1] < 1 ? [value[0], value[1]] : null;
  } catch { return null; }
}

export function save(fractions: Fractions) {
  try { localStorage.setItem(STORAGE_KEY, JSON.stringify(fractions)); } catch {  }
}

export function widths(fractions: Fractions, available: number): [number, number] {
  const minimum = Math.min(MIN_COLUMN, available / 3);
  const right = Math.max(minimum, Math.min(fractions[1] * available, available - minimum * 2));
  const left = Math.max(minimum, Math.min(fractions[0] * available, available - right - minimum));
  return [left, right];
}

export function template(fractions: Fractions, available: number) {
  const [left, right] = widths(fractions, available);
  return `${left}px 5px minmax(0, 1fr) 5px ${right}px`;
}

export function resized(value: Fractions, available: number, index: number, delta: number): Fractions {
  if (available <= 0) return value;
  const [left, right] = widths(value, available);
  const middle = available - left - right;
  const minimum = Math.min(MIN_COLUMN, available / 3);
  if (index === 0) {
    const next = Math.max(minimum, Math.min(left + middle - minimum, left + delta));
    return [next / available, right / available];
  }
  const next = Math.max(minimum, Math.min(right + middle - minimum, right - delta));
  return [left / available, next / available];
}
