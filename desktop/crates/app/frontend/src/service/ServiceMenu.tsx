import { useEffect, useId, useLayoutEffect, useRef, useState } from 'react';
import { Icon } from '../ui/Icons';
import ActionMenu from '../ui/ActionMenu';
import { invoke, isTauri } from '../api/tauri';
import { isPast, type LiveService, type Service } from '../api/models';
import { copyItem } from './serviceItems';
import { useTemplateFlows } from './useTemplateFlows';

type Props = {
  live: LiveService | null;
  services: Service[];
  persist: (service: Service) => Promise<void>;
  onLoad: (serviceId: string) => Promise<boolean>;
  onEdit: () => void;
  onListChanged: () => Promise<void>;
  confirm: (message: string, action: string) => Promise<boolean>;
  onError: (message: string) => void;
};

const when = (ms: number) => new Date(ms).toLocaleString(undefined, { weekday: 'short', month: 'short', day: 'numeric', hour: 'numeric', minute: '2-digit' });
const itemCount = (service: Service) => service.items.filter(item => item.content.kind !== 'header').length;

export default function ServiceMenu({ live, services, persist, onLoad, onEdit, onListChanged, confirm, onError }: Props) {
  const project = live?.service ?? null;
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState('');
  const [working, setWorking] = useState(false);
  const [renaming, setRenaming] = useState<{ id: string; name: string } | null>(null);
  const root = useRef<HTMLDivElement>(null);
  const trigger = useRef<HTMLButtonElement>(null);
  const search = useRef<HTMLInputElement>(null);
  const popoverId = useId();
  const flows = useTemplateFlows({ onError, onCreated: async created => { await onListChanged(); if (await onLoad(created.id)) close(); } });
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

  function close() { setOpen(false); setRenaming(null); setQuery(''); }
  async function act(work: () => Promise<void>) {
    if (working) return;
    setWorking(true);
    try { await work(); } catch (error) { onError(String(error)); } finally { setWorking(false); }
  }
  async function saveService(id: string, change: (service: Service) => Service) {
    if (project?.id === id) await persist(change(project));
    else await invoke('save_service', { service: change(await invoke<Service>('get_service', { serviceId: id })) });
    await onListChanged();
  }
  async function duplicate(service: Service, load = false) {
    const created = await invoke<Service>('create_service', { title: `${service.title} (copy)`, scheduledAtMs: Date.now() });
    const items = service.items.map(copyItem).map(item => item.content.kind === 'song' ? { ...item, content: { ...item.content, versionId: undefined } } : item);
    if (items.length) await invoke('save_service', { service: { ...created, items } });
    await onListChanged();
    if (load && await onLoad(created.id)) close();
  }
  async function addDemo() {
    const service = await invoke<Service>('add_demo_service');
    await onListChanged();
    setQuery(service.title);
  }
  async function end(service: Service) {
    if (!(await confirm(`End “${service.title}”? Its songs keep the words they have now, even if the library changes later.`, 'End service'))) return;
    await invoke('end_service', { serviceId: service.id }); await onListChanged();
  }
  const queryText = query.trim().toLowerCase();
  const matches = services.filter(service => !queryText || `${service.title} ${service.leader ?? ''} ${when(service.scheduledAtMs)}`.toLowerCase().includes(queryText));
  const groups = [
    { label: 'Upcoming & today', items: matches.filter(service => !isPast(service)).sort((a, b) => a.scheduledAtMs - b.scheduledAtMs) },
    { label: 'Past services', items: matches.filter(service => isPast(service)).sort((a, b) => b.scheduledAtMs - a.scheduledAtMs) },
  ];

  return <>
    <div className="service-menu rundown-service" ref={root}>
      <div className="service-heading">
        <button ref={trigger} className="service-name" aria-label={project ? `Switch service, ${project.title}` : 'Choose a service'} aria-haspopup="dialog" aria-expanded={open} aria-controls={open ? popoverId : undefined} disabled={working}
          onClick={() => open ? close() : setOpen(true)}>
          <span>{project?.title || 'Choose a service'}</span><Icon name="chevron"/>
        </button>
        {!project && <button className="service-new" disabled={working} onClick={() => { close(); flows.newService(); }} aria-label="New service" title="New service"><Icon name="plus"/></button>}
        {project && <ActionMenu label="Service actions" disabled={working}>
          <button role="menuitem" onClick={() => { close(); flows.newService(); }}><Icon name="plus"/>New service</button>
          <button role="menuitem" onClick={() => { close(); onEdit(); }}><Icon name="edit"/>Service details</button>
          <button role="menuitem" onClick={() => void act(() => duplicate(project, true))}><Icon name="copy"/>Duplicate service</button>
          <button role="menuitem" onClick={() => { close(); flows.saveAsTemplate(project); }}><Icon name="template"/>Save as template…</button>
          <button role="menuitem" onClick={() => { close(); flows.editTemplates(); }}><Icon name="template"/>Manage templates…</button>
          {!isPast(project) && <button role="menuitem" onClick={() => void act(() => end(project))}>End service…</button>}
        </ActionMenu>}
      </div>
      {project && <div className="service-context"><time dateTime={new Date(project.scheduledAtMs).toISOString()}>{when(project.scheduledAtMs)}</time>{project.leader && <span title={project.leader}>{project.leader}</span>}{isPast(project) && <span title="Song versions are preserved">Past</span>}</div>}
      {open && <div className="service-popover" id={popoverId} role="dialog" aria-label="Switch service" data-covers-monitors="">
        <div className="service-search"><Icon name="search"/><input ref={search} aria-label="Find a service" placeholder="Find a service…" value={query} onChange={event => setQuery(event.target.value)}/></div>
        <div className="service-list" aria-busy={working}>
          {groups.filter(group => group.items.length).map(group => <div className="service-list-group" key={group.label}>
            <h3>{group.label}</h3>
            {group.items.map(service => <div key={service.id} className={`service-row${service.id === project?.id ? ' is-current' : ''}`}>
              {renaming?.id === service.id ? <form className="service-rename" onSubmit={event => {
                event.preventDefault(); const title = renaming.name.trim();
                if (title) { setRenaming(null); void act(() => saveService(service.id, original => ({ ...original, title }))); }
              }}><input autoFocus aria-label="Service name" value={renaming.name} onChange={event => setRenaming({ id: service.id, name: event.target.value })} onBlur={() => setRenaming(null)}/></form>
                : <button className="service-row-main" disabled={working} onClick={() => {
                  if (service.id === project?.id) { close(); return; }
                  void act(async () => { if (await onLoad(service.id)) close(); });
                }}>
                  <span className="service-date"><b>{new Date(service.scheduledAtMs).getDate()}</b><small>{new Date(service.scheduledAtMs).toLocaleString(undefined, { month: 'short' })}</small></span>
                  <span className="service-row-text"><strong>{service.title}</strong><small>{when(service.scheduledAtMs)}</small><small className="service-row-meta"><span>{itemCount(service)} items</span>{service.leader && <span>{service.leader}</span>}</small></span>
                  {service.id === project?.id && <span className="service-loaded">Loaded</span>}
                </button>}
              <ActionMenu label={`Actions for ${service.title}`} disabled={working}>
                <button role="menuitem" onClick={() => setRenaming({ id: service.id, name: service.title })}><Icon name="edit"/>Rename</button>
                <button role="menuitem" onClick={() => void act(() => duplicate(service))}><Icon name="copy"/>Duplicate</button>
                <button role="menuitem" onClick={() => { close(); flows.saveAsTemplate(service); }}><Icon name="template"/>Save as template…</button>
                {!isPast(service) && <button role="menuitem" onClick={() => void act(() => end(service))}>End service…</button>}
                <button role="menuitem" className="danger" disabled={service.id === project?.id} title={service.id === project?.id ? 'Load another service first' : undefined} onClick={() => void act(async () => {
                  if (!(await confirm(`Delete “${service.title}”? This cannot be undone.`, 'Delete'))) return;
                  await invoke('delete_service', { serviceId: service.id }); await onListChanged();
                })}><Icon name="trash"/>Delete service…</button>
              </ActionMenu>
            </div>)}
          </div>)}
          {!matches.length && <p className="empty-panel">{queryText ? 'No services match your search.' : 'Create your first service to get started.'}</p>}
        </div>
        <div className="service-popover-foot"><button className="primary-action" disabled={working} onClick={() => { close(); flows.newService(); }}><Icon name="plus"/>New service</button><button disabled={working} onClick={() => { close(); flows.editTemplates(); }}><Icon name="template"/>Templates</button>{isTauri() && <button disabled={working} aria-label="Add demo service" title="Add the bundled Demo Sunday Service" onClick={() => void act(addDemo)}>Demo service</button>}</div>
      </div>}
    </div>
    {flows.dialogs}
  </>;
}
