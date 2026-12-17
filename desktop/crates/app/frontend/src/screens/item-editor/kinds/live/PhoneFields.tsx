import { useEffect, useState } from 'react';
import { getSenders, setSendersEnabled, type Senders } from '../../../../api/liveSources';
import type { CaptureSource } from '../../../../api/models';

export function PhoneFields({ source, onSource }: { source: CaptureSource | null; onSource: (source: CaptureSource) => void }) {
  const [senders, setSenders] = useState<Senders | null>(null);
  const [error, setError] = useState('');
  useEffect(() => {
    let alive = true;
    const load = () => void getSenders().then(s => { if (alive) setSenders(s); }).catch(e => { if (alive) setError(String(e)); });
    load();
    const timer = window.setInterval(load, 2000);
    return () => { alive = false; window.clearInterval(timer); };
  }, []);
  const toggle = (enabled: boolean) => void setSendersEnabled(enabled).then(() => getSenders()).then(setSenders).catch(e => setError(String(e)));
  const chosen = senders?.links.find(l => `phone:${l.slot}` === source?.id);
  const label = (slot: number, name: string | null, screen: boolean) => `Sender ${slot} (${name ? `${name}${screen ? ', screen' : ''}` : 'waiting for a phone'})`;
  return <div className="capture-sources phone-fields">
    <small>Phones, tablets and laptops</small>
    {error && <p role="alert" className="ui-error">{error}</p>}
    {senders?.error && <p role="alert" className="ui-error">{senders.error}</p>}
    <label className="setting-check"><input type="checkbox" checked={senders?.enabled ?? false} onChange={e => toggle(e.target.checked)}/>Let phones and laptops on this network send video</label>
    {senders?.enabled && senders.links.map(l => <label key={l.slot} className="setting-check"><input type="radio" name="live-source" checked={source?.id === `phone:${l.slot}`} onChange={() => onSource({ kind: 'phone', id: `phone:${l.slot}`, name: label(l.slot, l.name, l.screen) })}/>{label(l.slot, l.name, l.screen)}</label>)}
    {chosen && <div className="sender-link">
      {chosen.qr_svg && <div className="sender-qr" role="img" aria-label={`Code for sender ${chosen.slot}`} dangerouslySetInnerHTML={{ __html: chosen.qr_svg }}/>}
      <div><small>On the phone, scan the code or open this address, then allow the camera. The browser warns that the connection is not private because PALTO signs its own certificate: choose to continue.</small><code>{chosen.url}</code></div>
    </div>}
    {!senders?.enabled && <small>Off until you turn it on. Nothing is reachable from the network while it is off.</small>}
    <small>Phones show a picture only while this item is live. Screen sharing works from computers and Android phones, not iPhones.</small>
  </div>;
}
