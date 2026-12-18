import { Icon } from '../../ui/Icons';
import { t } from '../../i18n';

type Props = { loaded: boolean; onInsert: (anchor: HTMLElement) => void };

export default function RundownEmpty({ loaded, onInsert }: Props) {
  if (!loaded) return <div className="rundown-empty"><Icon name="template"/><h3>{t("Start with a service")}</h3><p>{t("Choose one above or create a service from a template.")}</p></div>;
  return <div className="rundown-empty"><Icon name="plus"/><h3>{t("Build your service")}</h3><p>{t("Add songs, media, Bible passages, and text in the order you’ll need them.")}</p>
    <button data-rundown-insert="" onClick={event => onInsert(event.currentTarget)}>{t("Add your first item")}<Icon name="right"/></button>
  </div>;
}
