import { useEffect, useId, useLayoutEffect, useRef, useState, type ReactNode } from 'react';
import { Icon } from '../../../ui/Icons';
import { isTauri } from '../../../api/tauri';
import ActionMenu from '../../../ui/ActionMenu';
import { isPast, type LiveService, type Service } from '../../../api/models';
import { useTemplateFlows } from '../../../modals/templates/useTemplateFlows';
import ServicePopover from './ServicePopover';
import { day } from './serviceDates';
import { useServiceCommands } from './useServiceCommands';
import { useServicePackages } from './useServicePackages';

type Props = {
  live: LiveService | null;
  services: Service[];
  persist: (service: Service) => Promise<void>;
  onLoad: (serviceId: string) => Promise<boolean>;
  onEdit: () => void;
  onListChanged: () => Promise<void>;
  confirm: (message: string, action: string) => Promise<boolean>;
  onError: (message: string) => void;
  tools?: ReactNode;
  actions?: ReactNode;
};

export default function ServiceMenu({ live, services, persist, onLoad, onEdit, onListChanged, confirm, onError, tools, actions }: Props) {
  const project = live?.service ?? null;
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState('');
  const [renaming, setRenaming] = useState<{ id: string; name: string } | null>(null);
  const root = useRef<HTMLDivElement>(null);
  const trigger = useRef<HTMLButtonElement>(null);
  const search = useRef<HTMLInputElement>(null);
  const popoverId = useId();
  const close = () => { setOpen(false); setRenaming(null); setQuery(''); };
  const commands = useServiceCommands({ project, persist, onLoad, onListChanged, confirm, onError, onLoaded: close });
  const { working, act } = commands;
  const flows = useTemplateFlows({ onError, onCreated: async created => { await onListChanged(); await commands.load(created.id); } });
  const packages = useServicePackages({ serviceId: project?.id, onImported: onListChanged, onOpen: commands.load, onError });
  useLayoutEffect(() => { if (open) search.current?.focus({ preventScroll: true }); }, [open]);
  useEffect(() => {
    if (!open) return;
    const away = (event: PointerEvent) => {
      if (!root.current?.contains(event.target as Node) && !(event.target as HTMLElement).closest('.rundown-action-menu')) {
        setOpen(false); setRenaming(null); setQuery('');
      }
    };
    const escape = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.defaultPrevented || document.querySelector('.rundown-action-menu')) return;
      event.preventDefault(); event.stopPropagation();
      if (renaming) setRenaming(null);
      else { setOpen(false); setQuery(''); trigger.current?.focus({ preventScroll: true }); }
    };
    document.addEventListener('pointerdown', away);
    document.addEventListener('keydown', escape);
    return () => { document.removeEventListener('pointerdown', away); document.removeEventListener('keydown', escape); };
  }, [open, renaming]);
  const newService = () => { close(); flows.newService(); };
  const editTemplates = () => { close(); flows.editTemplates(); };
  const saveAsTemplate = (service: Service) => { close(); flows.saveAsTemplate(service); };

  return <>
    <div className="service-menu rundown-service" ref={root}>
      <div className="service-heading">
        <div className="service-box">
          <button ref={trigger} className="service-name" aria-label={project ? `Switch service, ${project.title}` : 'Choose a service'} aria-haspopup="dialog" aria-expanded={open} aria-controls={open ? popoverId : undefined} disabled={working}
            onClick={() => open ? close() : setOpen(true)}>
            <span>{project?.title || 'Choose a service'}</span>{project && <small>{day(project.scheduledAtMs)}</small>}<Icon name="chevron"/>
          </button>
        {!project && <button className="service-new" disabled={working} onClick={newService} aria-label="New service" title="New service"><Icon name="plus"/></button>}
        {project && <ActionMenu label="Service actions" disabled={working}>
          <button role="menuitem" onClick={newService}><Icon name="plus"/>New service</button>
          <button role="menuitem" onClick={() => { close(); onEdit(); }}><Icon name="edit"/>Service details</button>
          <button role="menuitem" onClick={() => void act(() => commands.duplicate(project, true))}><Icon name="copy"/>Duplicate service</button>
          <button role="menuitem" onClick={() => saveAsTemplate(project)}><Icon name="template"/>Save as template…</button>
          <button role="menuitem" onClick={editTemplates}><Icon name="template"/>Manage templates…</button>
          <button role="menuitem" disabled={!isTauri() || packages.busy} onClick={() => { close(); void packages.exportPackage(true); }}><Icon name="export"/>Export package…</button>
          <button role="menuitem" disabled={!isTauri() || packages.busy} onClick={() => { close(); void packages.exportPackage(false); }}><Icon name="export"/>Export package without media…</button>
          <button role="menuitem" disabled={!isTauri() || packages.busy} onClick={() => { close(); void packages.importPackage(); }}><Icon name="import"/>Import package…</button>
          {!isPast(project) && <button role="menuitem" onClick={() => void act(() => commands.end(project))}>End service…</button>}
        </ActionMenu>}
        </div>
        {actions}
        {tools && <div className="service-status">{tools}</div>}
      </div>
      {open && <ServicePopover id={popoverId} search={search} services={services} currentId={project?.id} query={query} renaming={renaming} commands={commands}
        onQuery={setQuery} onRenaming={setRenaming} onClose={close} onNewService={newService} onTemplates={editTemplates} onSaveAsTemplate={saveAsTemplate} onImportPackage={() => { close(); void packages.importPackage(); }}/>}
    </div>
    {flows.dialogs}
    {packages.dialog}
  </>;
}
