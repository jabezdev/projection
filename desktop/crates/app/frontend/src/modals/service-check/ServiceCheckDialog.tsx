import { useEffect, useState } from 'react';
import { invoke } from '../../api/tauri';
import { clearNotices, noticesText, useNotices } from '../../api/noticeLog';
import Modal from '../../ui/modal/Modal';
import type { Check, Finding } from './useServiceCheck';

type Props = { onClose: () => void; onSettings: (tab: string) => void };

const plural = (count: number, one: string, many: string) => `${count} ${count === 1 ? one : many}`;

function Problem({ finding }: { finding: Finding }) {
  return <li data-level={finding.level}>
    <span className="service-check-area">{finding.area}</span>
    <strong>{finding.text}</strong>
    {finding.next && <p><span>What to do</span>{finding.next}</p>}
  </li>;
}

export default function ServiceCheckDialog({ onClose, onSettings }: Props) {
  const [check, setCheck] = useState<Check | null | undefined>(null);
  const [error, setError] = useState('');
  const [copied, setCopied] = useState(false);
  const notices = useNotices();
  const [round, setRound] = useState(0);
  useEffect(() => {
    let current = true;
    void invoke<Check | undefined>('check_service', { full: true }).then(result => { if (current) setCheck(result); }, e => { if (current) { setError(String(e)); setCheck(undefined); } });
    return () => { current = false; };
  }, [round]);
  const run = () => { setCheck(null); setError(''); setRound(n => n + 1); };
  const copy = () => void navigator.clipboard.writeText(noticesText(notices)).then(() => setCopied(true), e => setError(String(e)));
  const count = check?.problems.length ?? 0;
  return <Modal onDismiss={onClose}>
    <section className="compact-modal service-check" role="dialog" aria-modal="true" aria-labelledby="service-check-title" aria-busy={check === null}>
      <header><h2 id="service-check-title">{check?.service ? `Check: ${check.service}` : 'Check the service'}</h2><button className="icon-button" aria-label="Close" onClick={onClose}>✕</button></header>
      {error && <p className="ui-error" role="alert">{error}</p>}
      {check === null && <p className="field-hint">Checking the service, the screens and this computer…</p>}
      {check === undefined && !error && <p className="field-hint">The service check is available in the desktop app.</p>}
      {check && <>
        <p className="service-check-summary" data-ready={count === 0}>{count === 0 ? 'Everything checked is ready.' : `${plural(count, 'thing needs', 'things need')} attention before the service. Nothing here stops you from going live.`}</p>
        {count > 0 && <ol className="service-check-list">{check.problems.map((finding, index) => <Problem key={`${finding.text}-${index}`} finding={finding}/>)}</ol>}
        {check.passed.length > 0 && <details><summary>{plural(check.passed.length, 'check passed', 'checks passed')}</summary><ul className="service-check-passed">{check.passed.map(line => <li key={line}>{line}</li>)}</ul></details>}
      </>}
      <details>
        <summary>{plural(notices.length, 'recent notice', 'recent notices')}</summary>
        {notices.length === 0 ? <p className="field-hint">Nothing has gone wrong since PALTO opened.</p> : <>
          <ul className="service-check-passed">{notices.map(notice => <li key={notice.at + notice.title + notice.detail}><strong>{notice.title}</strong> {new Date(notice.at).toLocaleTimeString()}<br/>{notice.detail}</li>)}</ul>
          <div className="service-check-tools"><button onClick={copy}>{copied ? 'Copied' : 'Copy the notices'}</button><button onClick={() => { clearNotices(); setCopied(false); }}>Clear</button></div>
        </>}
      </details>
      <div className="modal-actions">
        <button onClick={() => { onClose(); onSettings('system'); }}>System settings</button>
        <button disabled={check === null} onClick={run}>Check again</button>
        <button autoFocus className="primary-action" onClick={onClose}>Done</button>
      </div>
    </section>
  </Modal>;
}
