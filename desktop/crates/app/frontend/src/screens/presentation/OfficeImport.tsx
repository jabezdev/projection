import { useState } from 'react';
import { Icon } from '../../ui/Icons';
import { chooseOfficeDocument, importGoogleSlides, type ChosenDocument } from '../../api/presentations';

type Props = { disabled: boolean; onChosen: (document: ChosenDocument) => Promise<void>; onProgress: (text: string) => void; onError: (message: string) => void };

export default function OfficeImport({ disabled, onChosen, onProgress, onError }: Props) {
  const [working, setWorking] = useState(false);
  const [google, setGoogle] = useState(false);
  const [address, setAddress] = useState('');
  async function run(message: string, load: () => Promise<ChosenDocument | null>): Promise<boolean> {
    setWorking(true); onError(''); onProgress(message);
    try {
      const document = await load();
      if (document) await onChosen(document);
      return true;
    } catch (e) { onError(String(e instanceof Error ? e.message : e)); return false; }
    finally { setWorking(false); onProgress(''); }
  }
  const off = disabled || working;
  return <>
    <button type="button" disabled={off} onClick={() => void run('Turning the file into pictures, this can take a minute…', chooseOfficeDocument)}><Icon name="plus"/>Import PowerPoint or Word…</button>
    <button type="button" disabled={off} aria-pressed={google} onClick={() => setGoogle(!google)}><Icon name="web"/>Google Slides link…</button>
    {google && <form className="web-address" onSubmit={e => { e.preventDefault(); void run('Downloading the deck from Google…', () => importGoogleSlides(address)).then(ok => { if (ok) setGoogle(false); }); }}>
      <input aria-label="Google Slides address" placeholder="Paste the link of a deck shared with anyone with the link" value={address} onChange={e => setAddress(e.target.value)} spellCheck={false} autoFocus/>
      <button type="submit" disabled={off || !address.trim()}>Import</button>
      <small>Needs the internet now, not during the service. For Canva, download the design as a PDF and use Import PDF.</small>
    </form>}
  </>;
}
