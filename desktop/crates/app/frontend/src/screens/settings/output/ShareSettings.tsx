import { useEffect, useState } from 'react';
import { invoke } from '../../../api/tauri';
import type { OutputDef } from '../../../output/outputs';
import type { FeedStatus } from './feed-status';

type Links = { browser: string; phone: string[]; qr_svg: string | null; phone_ready: boolean };
type Props = { output: OutputDef; status?: FeedStatus; onChange: (changes: Partial<OutputDef>) => void; onError: (message: string) => void };

export default function ShareSettings({ output, status, onChange, onError }: Props) {
  const [links, setLinks] = useState<Links | null>(null);
  const [copied, setCopied] = useState('');
  const shared = Boolean(output.share);
  useEffect(() => {
    if (!shared || !output.share?.key) return;
    let disposed = false;
    void invoke<Links>('get_output_links', { output: output.id })
      .then(value => { if (!disposed) setLinks(value); })
      .catch(e => onError(String(e)));
    return () => { disposed = true; };
  }, [shared, output.id, output.share?.key, onError]);
  const copy = (text: string) => {
    void navigator.clipboard?.writeText(text).then(() => setCopied(text)).catch(() => {});
  };
  return <fieldset>
    <legend>Web page</legend>
    <label className="check">
      <input type="checkbox" checked={shared} onChange={e => onChange({ share: e.target.checked ? { key: '' } : undefined })}/>
      Share this output as a web page (OBS or vMix browser source, phones, tablets, TVs)
    </label>
    {shared && links && <>
      <small>OBS or vMix on this computer: add a Browser source with this address. Its background is transparent.</small>
      <div className="feed-link">
        <code className="remote-url">{links.browser}</code>
        <button type="button" onClick={() => copy(links.browser)}>{copied === links.browser ? 'Copied' : 'Copy'}</button>
      </div>
      {links.phone_ready
        ? <>
          <small>To watch on a phone or TV on the same Wi-Fi, open:</small>
          {links.phone.map(url => <div className="feed-link" key={url}>
            <code className="remote-url">{url}</code>
            <button type="button" onClick={() => copy(url)}>{copied === url ? 'Copied' : 'Copy'}</button>
          </div>)}
          {links.qr_svg && <div className="remote-qr" aria-label="QR code for the phone address" dangerouslySetInnerHTML={{ __html: links.qr_svg }}/>}
        </>
        : <small>To watch on phones and other computers, allow them in Settings, Remote. Only people who have this address can see the picture.</small>}
      <small>{status && status.viewers > 0 ? `${status.viewers} page${status.viewers > 1 ? 's' : ''} open.` : 'No page is open.'} Turning sharing off and on again makes a new address.</small>
    </>}
  </fieldset>;
}
