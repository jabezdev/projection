import { useState } from 'react';
import { checkWebAddress } from '../../../api/liveSources';
import type { CaptureSource } from '../../../api/models';

export default function WebAddressForm({ initial = '', submit = 'Add', onAdd }: { initial?: string; submit?: string; onAdd: (source: CaptureSource) => void }) {
  const [address, setAddress] = useState(initial);
  const [error, setError] = useState('');
  const add = (event: { preventDefault: () => void }) => {
    event.preventDefault();
    setError('');
    void checkWebAddress(address).then(found => onAdd({ kind: 'web', id: address.trim(), name: found.label })).catch(e => setError(e instanceof Error ? e.message : String(e)));
  };
  return <form className="web-address" onSubmit={add}>
    <input aria-label="Web address" placeholder="Paste a web page, YouTube, Google Slides or Canva link" value={address} onChange={e => setAddress(e.target.value)} spellCheck={false} autoFocus={!initial}/>
    <button type="submit" disabled={!address.trim()}>{submit}</button>
    {error && <small role="alert" className="ui-error">{error}</small>}
  </form>;
}
