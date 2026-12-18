import { t } from '../i18n';
export type Issue = { title: string; detail: string };

const BY_MESSAGE: [RegExp, string][] = [
  [/^Failed to save service/, t("Your last change was not saved")],
  [/^Failed to load service/, t("The service did not open")],
  [/^Failed to (undo|redo)/, t("Undo or redo did not work")],
];

const BY_SOURCE: Record<string, string> = {
  navigation: t("There is no service to move through"),
  media: t("The media control did nothing"),
  music: t("The music did not play"),
  remote: t("A command from the phone remote failed"),
  service: t("The service could not be changed"),
};

export function describeIssue(detail: string, source?: string): Issue {
  const title = BY_MESSAGE.find(([pattern]) => pattern.test(detail))?.[1] ?? (source && BY_SOURCE[source]) ?? t("The last action did not finish");
  return { title, detail };
}
