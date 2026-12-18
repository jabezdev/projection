import { defaultCaptureOptions, defaultVideoOptions, type CaptureInput, type ServiceItem, type SlideSection, type VideoOptions } from '../../../api/models';

export function withOptions(source: ServiceItem, change: Partial<VideoOptions>): ServiceItem {
  if (source.content.kind !== 'media') return source;
  const options = { ...defaultVideoOptions, ...source.content.options, ...change };
  for (const key of ['fit', 'advance_ms'] as const) if (options[key] === undefined) delete options[key];
  return { ...source, content: { ...source.content, options } };
}

export function withSections(source: ServiceItem, sections: SlideSection[]): ServiceItem {
  if (source.content.kind !== 'presentation') return source;
  const sorted = [...sections].sort((a, b) => a.start - b.start);
  return { ...source, content: { ...source.content, sections: sorted.length ? sorted : undefined } };
}

export function withPresentation(source: ServiceItem, change: { advance_ms?: number; looping?: boolean }): ServiceItem {
  if (source.content.kind !== 'presentation') return source;
  const next = { ...source.content, ...change };
  if (!next.advance_ms) delete next.advance_ms;
  if (!next.looping) delete next.looping;
  return { ...source, content: next };
}

export function inputsOf(source: ServiceItem): CaptureInput[] {
  if (source.content.kind !== 'capture') return [];
  if (source.content.inputs?.length) return source.content.inputs;
  return source.content.source ? [{ source: source.content.source, options: source.content.options }] : [];
}

export function withInputs(source: ServiceItem, inputs: CaptureInput[]): ServiceItem {
  if (source.content.kind !== 'capture') return source;
  const first = inputs[0];
  return { ...source, content: { kind: 'capture', options: first?.options ?? defaultCaptureOptions, source: first?.source, inputs: inputs.length > 1 ? inputs : undefined } };
}
