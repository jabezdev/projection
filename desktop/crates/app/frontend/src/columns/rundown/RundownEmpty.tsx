import { Icon } from '../../ui/Icons';

type Props = { loaded: boolean; onInsert: (anchor: HTMLElement) => void };

export default function RundownEmpty({ loaded, onInsert }: Props) {
  if (!loaded) return <div className="rundown-empty"><Icon name="template"/><h3>Start with a service</h3><p>Choose one above or create a service from a template.</p></div>;
  return <div className="rundown-empty"><Icon name="plus"/><h3>Build your service</h3><p>Add songs, media, Bible passages, and text in the order you’ll need them.</p>
    <button data-rundown-insert="" onClick={event => onInsert(event.currentTarget)}>Add your first item<Icon name="right"/></button>
  </div>;
}
