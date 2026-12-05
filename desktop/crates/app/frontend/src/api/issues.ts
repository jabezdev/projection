export type Issue = { title: string; detail: string };

const BY_MESSAGE: [RegExp, string][] = [
  [/^Failed to save service/, 'Your last change was not saved'],
  [/^Failed to load service/, 'The service did not open'],
  [/^Failed to (undo|redo)/, 'Undo or redo did not work'],
];

const BY_SOURCE: Record<string, string> = {
  navigation: 'There is no service to move through',
  media: 'The media control did nothing',
  music: 'The music did not play',
  remote: 'A command from the phone remote failed',
  service: 'The service could not be changed',
};

export function describeIssue(detail: string, source?: string): Issue {
  const title = BY_MESSAGE.find(([pattern]) => pattern.test(detail))?.[1] ?? (source && BY_SOURCE[source]) ?? 'The last action did not finish';
  return { title, detail };
}
