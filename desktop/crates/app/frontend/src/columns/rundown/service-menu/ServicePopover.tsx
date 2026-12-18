import type { RefObject } from 'react';
import { Icon } from '../../../ui/Icons';
import { isTauri } from '../../../api/tauri';
import { isPast, type Service } from '../../../api/models';
import ServiceRow from './ServiceRow';
import { when } from './serviceDates';
import type { ServiceCommands } from './useServiceCommands';
import { t } from '../../../i18n';

type Props = {
  id: string;
  search: RefObject<HTMLInputElement | null>;
  services: Service[];
  currentId?: string;
  query: string;
  renaming: { id: string; name: string } | null;
  commands: ServiceCommands;
  onQuery: (query: string) => void;
  onRenaming: (renaming: { id: string; name: string } | null) => void;
  onClose: () => void;
  onNewService: () => void;
  onTemplates: () => void;
  onSaveAsTemplate: (service: Service) => void;
};

export default function ServicePopover({ id, search, services, currentId, query, renaming, commands, onQuery, onRenaming, onClose, onNewService, onTemplates, onSaveAsTemplate }: Props) {
  const { working, act } = commands;
  const queryText = query.trim().toLowerCase();
  const matches = services.filter(service => !queryText || `${service.title} ${service.leader ?? ''} ${when(service.scheduledAtMs)}`.toLowerCase().includes(queryText));
  const groups = [
    { label: t("Upcoming & today"), items: matches.filter(service => !isPast(service)).sort((a, b) => a.scheduledAtMs - b.scheduledAtMs) },
    { label: t("Past services"), items: matches.filter(service => isPast(service)).sort((a, b) => b.scheduledAtMs - a.scheduledAtMs) },
  ];
  return <div className="service-popover" id={id} role="dialog" aria-label={t("Switch service")} data-covers-monitors="">
    <div className="service-search"><Icon name="search"/><input ref={search} aria-label={t("Find a service")} placeholder={t("Find a service…")} value={query} onChange={event => onQuery(event.target.value)}/></div>
    <div className="service-list" aria-busy={working}>
      {groups.filter(group => group.items.length).map(group => <div className="service-list-group" key={group.label}>
        <h3>{group.label}</h3>
        {group.items.map(service => <ServiceRow key={service.id} service={service} current={service.id === currentId} commands={commands} onClose={onClose} onSaveAsTemplate={onSaveAsTemplate}
          renaming={renaming?.id === service.id ? renaming.name : null} onRenaming={name => onRenaming(name === null ? null : { id: service.id, name })}/>)}
      </div>)}
      {!matches.length && <p className="empty-panel">{queryText ? t("No services match your search.") : t("Create your first service to get started.")}</p>}
    </div>
    <div className="service-popover-foot">
      <button className="primary-action" disabled={working} onClick={onNewService}><Icon name="plus"/>{t("New service")}</button>
      <button disabled={working} onClick={onTemplates}><Icon name="template"/>{t("Templates")}</button>
      {isTauri() && <button disabled={working} aria-label={t("Add demo service")} title={t("Add the bundled Demo Sunday Service")} onClick={() => void act(async () => onQuery((await commands.addDemo()).title))}>{t("Demo service")}</button>}
    </div>
  </div>;
}
