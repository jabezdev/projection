import type { Widget } from '../api/models';

export type WidgetType = Widget['type'];

export const widgetTypes: [WidgetType, string][] = [['quiz', 'Quiz'], ['feed', 'News feed'], ['weather', 'Weather'], ['giving', 'Giving link']];
export const WAITING = 'Waiting for the first update. PALTO fetches it in the background.';

export function newWidget(type: WidgetType): Widget {
  if (type === 'quiz') return { type, questions: [{ prompt: '', choices: ['', ''] }] };
  if (type === 'feed') return { type, url: '', count: 5 };
  if (type === 'weather') return { type, place: '', days: 3 };
  return { type, label: 'Give online', url: '' };
}

export function widgetLabel(widget: Widget) {
  return widgetTypes.find(([type]) => type === widget.type)?.[1] ?? 'Widget';
}

export function host(url: string) {
  const rest = url.trim().split('://').at(-1) ?? '';
  return (rest.split(/[/?#]/)[0] ?? '').replace(/^www\./, '');
}

export function widgetTitle(widget: Widget) {
  if (widget.type === 'weather' && widget.place.trim()) return `Weather: ${widget.place.trim()}`;
  if (widget.type === 'feed' && widget.url.trim()) return `News: ${host(widget.url)}`;
  if (widget.type === 'giving' && widget.label.trim()) return widget.label.trim();
  return widgetLabel(widget);
}

const letter = (index: number) => String.fromCharCode(65 + (index % 26));

export function widgetSteps(widget: Widget): string[] {
  if (widget.type === 'giving') {
    const url = widget.url.trim().split('://').at(-1)?.replace(/\/+$/, '') ?? '';
    return [[widget.label.trim(), url, widget.note?.trim() ?? ''].filter(Boolean).join('\n\n')];
  }
  if (widget.type !== 'quiz') return [WAITING];
  return widget.questions.flatMap((question, n) => {
    const choices = question.choices.map((choice, i) => `${letter(i)}. ${choice.trim()}`);
    const ask = [`Question ${n + 1} of ${widget.questions.length}\n\n${question.prompt.trim()}`, ...(choices.length ? [choices.join('\n')] : [])].join('\n\n');
    const answer = question.answer === undefined ? undefined : question.choices[question.answer];
    return answer === undefined || question.answer === undefined ? [ask] : [ask, `Answer\n\n${letter(question.answer)}. ${answer.trim()}`];
  });
}

export function widgetIssue(widget: Widget) {
  if (widget.type === 'quiz') {
    if (!widget.questions.some(question => question.prompt.trim())) return 'Type at least one question.';
    return widget.questions.some(question => question.answer !== undefined && !question.choices[question.answer]?.trim()) ? 'A correct answer points at an empty choice.' : '';
  }
  if (widget.type === 'feed') return /^https?:\/\/\S+$/i.test(widget.url.trim()) ? '' : 'Type the feed address, starting with https://.';
  if (widget.type === 'weather') return widget.place.trim() ? '' : 'Type a town or city.';
  return widget.url.trim() ? '' : 'Type the giving link.';
}
