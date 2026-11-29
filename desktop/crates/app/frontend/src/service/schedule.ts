import type { ServiceItem } from '../api/models.ts';

function isHeader(item: ServiceItem): boolean {
  return item.content.kind === 'header';
}

function sectionEnd(items: ServiceItem[], headerIndex: number): number {
  let end = headerIndex + 1;
  while (end < items.length && !isHeader(items[end])) end++;
  return end;
}

function deepEqual(a: unknown, b: unknown): boolean {
  if (a === b) return true;
  if (typeof a === 'number' && typeof b === 'number' && Number.isNaN(a) && Number.isNaN(b)) return true;
  if (typeof a !== typeof b || a === null || b === null) return false;
  if (Array.isArray(a) || Array.isArray(b)) {
    if (!Array.isArray(a) || !Array.isArray(b) || a.length !== b.length) return false;
    return a.every((item, index) => deepEqual(item, b[index]));
  }
  if (typeof a === 'object' && typeof b === 'object') {
    const left = a as Record<string, unknown>;
    const right = b as Record<string, unknown>;
    const keys = new Set([...Object.keys(left), ...Object.keys(right)]);
    for (const key of keys) {
      if (!deepEqual(left[key], right[key])) return false;
    }
    return true;
  }
  return false;
}

function formatFieldList(fields: string[]): string {
  if (fields.length === 1) return fields[0];
  if (fields.length === 2) return `${fields[0]} and ${fields[1]}`;
  return `${fields.slice(0, -1).join(', ')}, and ${fields[fields.length - 1]}`;
}

export function insertItems(items: ServiceItem[], added: ServiceItem[], after: string | null): ServiceItem[] {
  if (after === null) return [...added, ...items];
  const index = items.findIndex(item => item.id === after);
  if (index < 0) throw new Error(`Cannot insert items: anchor "${after}" was not found.`);
  return [...items.slice(0, index + 1), ...added, ...items.slice(index + 1)];
}

export function moveItems(items: ServiceItem[], id: string, targetId: string, before: boolean): ServiceItem[] {
  const from = items.findIndex(item => item.id === id);
  if (from < 0) throw new Error(`Cannot move item: "${id}" was not found.`);
  let targetIndex = items.findIndex(item => item.id === targetId);
  if (targetIndex < 0) throw new Error(`Cannot move item: target "${targetId}" was not found.`);

  const end = isHeader(items[from]) ? sectionEnd(items, from) : from + 1;
  if (targetIndex >= from && targetIndex < end) return [...items];

  // Inserting a heading in the middle of another section would silently adopt
  // that section's remaining items. Move sections only across whole sections.
  if (isHeader(items[from]) && !isHeader(items[targetIndex])) {
    while (targetIndex > 0 && !isHeader(items[targetIndex])) targetIndex--;
    if (!isHeader(items[targetIndex])) throw new Error('Drop a section onto another section heading to keep its items together.');
    targetId = items[targetIndex].id;
  }

  const block = items.slice(from, end);
  const rest = [...items.slice(0, from), ...items.slice(end)];
  let at = rest.findIndex(item => item.id === targetId);
  if (!before) {
    at++;
    if (isHeader(block[0]) && isHeader(rest[at - 1])) {
      at = sectionEnd(rest, at - 1);
    }
  }
  return [...rest.slice(0, at), ...block, ...rest.slice(at)];
}

export function removeItems(items: ServiceItem[], id: string, withSectionItems: boolean = false): ServiceItem[] {
  const index = items.findIndex(item => item.id === id);
  if (index < 0) return [...items];
  const end = withSectionItems && isHeader(items[index]) ? sectionEnd(items, index) : index + 1;
  return [...items.slice(0, index), ...items.slice(end)];
}

export function replaceItem(items: ServiceItem[], saved: ServiceItem, original?: ServiceItem): ServiceItem[] {
  if (original !== undefined && original.id !== saved.id) {
    throw new Error(`Cannot save item "${saved.id}": original item ID "${original.id}" does not match.`);
  }
  const index = items.findIndex(item => item.id === saved.id);
  if (index < 0) {
    throw new Error('This item was removed from the service and cannot be saved.');
  }
  if (original === undefined) {
    return [...items.slice(0, index), structuredClone(saved), ...items.slice(index + 1)];
  }

  const latest = items[index];
  const origRecord = original as Record<string, unknown>;
  const savedRecord = saved as Record<string, unknown>;
  const latestRecord = latest as Record<string, unknown>;
  const merged = structuredClone(latest) as Record<string, unknown>;

  const keys = new Set<string>([
    ...Object.keys(origRecord),
    ...Object.keys(savedRecord),
    ...Object.keys(latestRecord),
  ]);
  keys.delete('id');

  const conflicts: string[] = [];
  for (const key of keys) {
    const origVal = origRecord[key];
    const savedVal = savedRecord[key];
    const latestVal = latestRecord[key];

    if (deepEqual(origVal, savedVal)) continue;
    if (deepEqual(latestVal, origVal)) {
      if (savedVal === undefined) delete merged[key];
      else merged[key] = structuredClone(savedVal);
      continue;
    }
    if (deepEqual(latestVal, savedVal)) {
      if (savedVal === undefined) delete merged[key];
      continue;
    }
    conflicts.push(key);
  }

  if (conflicts.length > 0) {
    throw new Error(
      `Conflict: this item's ${formatFieldList(conflicts)} changed while you were editing. Reopen it to review the latest version.`,
    );
  }

  return [...items.slice(0, index), merged as ServiceItem, ...items.slice(index + 1)];
}
