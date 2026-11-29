import { Icon } from '../../../ui/Icons';
import ActionMenu from '../../../ui/ActionMenu';
import { isPast, type Service } from '../../../api/models';
import { itemCount, when } from './serviceDates';
import type { ServiceCommands } from './useServiceCommands';

type Props = {
  service: Service;
  current: boolean;
  renaming: string | null;
  commands: ServiceCommands;
  onRenaming: (name: string | null) => void;
  onClose: () => void;
  onSaveAsTemplate: (service: Service) => void;
};

export default function ServiceRow({ service, current, renaming, commands, onRenaming, onClose, onSaveAsTemplate }: Props) {
  const { working, act } = commands;
  return <div className={`service-row${current ? ' is-current' : ''}`}>
    {renaming !== null ? <form className="service-rename" onSubmit={event => {
      event.preventDefault(); const title = renaming.trim();
      if (title) { onRenaming(null); void act(() => commands.rename(service.id, title)); }
    }}><input autoFocus aria-label="Service name" value={renaming} onChange={event => onRenaming(event.target.value)} onBlur={() => onRenaming(null)}/></form>
      : <button className="service-row-main" disabled={working} onClick={() => {
        if (current) { onClose(); return; }
        void act(() => commands.load(service.id));
      }}>
        <span className="service-date"><b>{new Date(service.scheduledAtMs).getDate()}</b><small>{new Date(service.scheduledAtMs).toLocaleString(undefined, { month: 'short' })}</small></span>
        <span className="service-row-text"><strong>{service.title}</strong><small>{when(service.scheduledAtMs)}</small><small className="service-row-meta"><span>{itemCount(service)} items</span>{service.leader && <span>{service.leader}</span>}</small></span>
        {current && <span className="service-loaded">Loaded</span>}
      </button>}
    <ActionMenu label={`Actions for ${service.title}`} disabled={working}>
      <button role="menuitem" onClick={() => onRenaming(service.title)}><Icon name="edit"/>Rename</button>
      <button role="menuitem" onClick={() => void act(() => commands.duplicate(service))}><Icon name="copy"/>Duplicate</button>
      <button role="menuitem" onClick={() => { onClose(); onSaveAsTemplate(service); }}><Icon name="template"/>Save as template…</button>
      {!isPast(service) && <button role="menuitem" onClick={() => void act(() => commands.end(service))}>End service…</button>}
      <button role="menuitem" className="danger" disabled={current} title={current ? 'Load another service first' : undefined} onClick={() => void act(() => commands.remove(service))}><Icon name="trash"/>Delete service…</button>
    </ActionMenu>
  </div>;
}
