import type { Presenter, Request } from './gearTypes';

const KINDS = [['pro_presenter', 'ProPresenter 7'], ['open_lp', 'OpenLP'], ['custom', 'Another program (web address)']] as const;
const PORTS = { pro_presenter: 1025, open_lp: 4316, custom: 80 };

function RequestRow({ label, request, onChange }: { label: string; request: Request; onChange: (request: Request) => void }) {
  return <div className="gear-request">
    <label>{label}<input aria-label={`${label} path`} value={request.path} placeholder="/api/next" onChange={e => onChange({ ...request, path: e.target.value })}/></label>
    <label>Method<select aria-label={`${label} method`} value={request.method === 'POST' ? 'POST' : 'GET'} onChange={e => onChange({ ...request, method: e.target.value })}><option>GET</option><option>POST</option></select></label>
  </div>;
}

type Props = { target: Presenter; index: number; onChange: (patch: Partial<Presenter>) => void; onRemove: () => void };

export default function PresenterRow({ target, index, onChange, onRemove }: Props) {
  return <div className="gear-device">
    <label className="setting-check"><input type="checkbox" checked={target.enabled} onChange={e => onChange({ enabled: e.target.checked })}/>Use this one</label>
    <label>Name<input aria-label={`Presenter ${index + 1} name`} value={target.name} placeholder="Overflow room" onChange={e => onChange({ name: e.target.value })}/></label>
    <label>Program<select aria-label={`Presenter ${index + 1} program`} value={target.kind} onChange={e => onChange({ kind: e.target.value as Presenter['kind'] })}>{KINDS.map(([id, label]) => <option key={id} value={id}>{label}</option>)}</select></label>
    <label>Address<input aria-label={`Presenter ${index + 1} address`} value={target.host} placeholder="192.168.1.70" onChange={e => onChange({ host: e.target.value })}/></label>
    <label>Port (0 for {PORTS[target.kind]})<input aria-label={`Presenter ${index + 1} port`} inputMode="numeric" value={target.port} onChange={e => onChange({ port: Number(e.target.value.replace(/\D/g, '')) || 0 })}/></label>
    {target.kind === 'custom' && <>
      <RequestRow label="Next" request={target.next} onChange={next => onChange({ next })}/>
      <RequestRow label="Previous" request={target.previous} onChange={previous => onChange({ previous })}/>
      <RequestRow label="Clear" request={target.clear} onChange={clear => onChange({ clear })}/>
    </>}
    <button onClick={onRemove}>Remove</button>
  </div>;
}
