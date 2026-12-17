import { useEffect, useState } from 'react';
import { listLayoutStarters, type LayoutKind, type Starter } from '../../api/layout';
import { blankLayout } from '../../layout/ops';
import { Icon } from '../../ui/Icons';
import Modal from '../../ui/modal/Modal';

type Props = { kind: LayoutKind; heading: string; onPick: (layout: Starter['layout'], name: string) => void; onClose: () => void };

function Thumb({ starter }: { starter: Starter }) {
  return <span className="le-thumb">{starter.layout.elements.map(e => (
    <i key={e.id} className={e.content.type === 'text' ? 'text' : e.content.type === 'qr' ? 'qr' : ''} style={{ left: `${e.x / 10}%`, top: `${e.y / 10}%`, width: `${e.w / 10}%`, height: `${e.h / 10}%` }}/>
  ))}</span>;
}

export default function StarterPicker({ kind, heading, onPick, onClose }: Props) {
  const [starters, setStarters] = useState<Starter[]>([]);
  const [error, setError] = useState('');
  useEffect(() => { listLayoutStarters().then(list => setStarters(list.filter(s => s.layout.kind === kind)), e => setError(String(e))); }, [kind]);
  return <Modal onDismiss={onClose}><section className="themes-modal" role="dialog" aria-modal="true" aria-label={heading}>
    <header className="themes-head"><div className="themes-title"><h2>{heading}</h2><p>Start from a ready-made layout or from an empty one. You can move, resize and restyle everything afterwards.</p></div>
      <button className="icon-button" aria-label="Close" onClick={onClose}><Icon name="close"/></button></header>
    <div className="themes-bar"><button onClick={() => onPick(blankLayout(kind), 'New layout')}><Icon name="plus"/><span>Empty layout</span></button><span className="grow"/></div>
    {error && <p role="alert" className="ui-error">{error}</p>}
    <div className="le-starters">{starters.map(s => <button key={s.id} onClick={() => onPick(structuredClone(s.layout), s.name)}><Thumb starter={s}/><strong>{s.name}</strong></button>)}</div>
    <footer className="themes-hint">Layouts are copied, so changing one later never changes a service that already uses it.</footer>
  </section></Modal>;
}
