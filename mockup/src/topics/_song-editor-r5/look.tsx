import { Btn, Col, Field, Modal, Muted, Row, Spacer, Tag } from '../../kit';
import type { Sheet } from '../song-editor-r2/shell';
import { DEFAULT_THEME, LookControls, Slide, themes, useLook, type Look, type LookState } from '../_song-editor-r4/shell';

export function ThemeEditor({ s, name, onClose }: { s: Sheet; name: string | null; onClose: () => void }) {
  const lk = useLook(name && themes.some(t => t.name === name) ? name : 'Clean', {});
  if (name === null) return null;
  const isNew = !themes.some(t => t.name === name);
  return <Modal open onClose={onClose} title={isNew ? 'New theme' : `Theme editor, ${name}`} w={1100}>
    <Row center gap={6}>
      <Field label="Theme name" value={isNew ? 'My theme' : name}/>
      {!isNew && <Muted>Used by 14 songs. Saving changes every song that uses it, except what a song changed for itself.</Muted>}
      {isNew && <Muted>Starts from “Clean”.</Muted>}
    </Row>
    <Row gap={12}>
      <Col grow gap={6}>
        <Slide look={lk.look} text={s.slideText} scale={0.3}/>
        <Row gap={4}>{s.strip.slice(0, 5).map((x, i) => <div key={i} style={{ flex: 1 }}><Slide look={lk.look} text={x.text} name={`${x.code}/${x.slide + 1}`} scale={0.06}/></div>)}</Row>
      </Col>
      <Col w={300} scroll style={{ maxHeight: 460 }}><LookControls lk={lk} note={lk.edited ? '• = not saved yet' : ''}/></Col>
    </Row>
    <Row gap={4}>
      {!isNew && <><Btn small>Duplicate</Btn><Btn small disabled={name === DEFAULT_THEME}>Delete</Btn><Btn small>Make default</Btn></>}
      <Spacer/><Btn onClick={onClose}>Cancel</Btn>{!isNew && <Btn small>Save as new…</Btn>}<Btn on onClick={onClose}>{isNew ? 'Create theme' : 'Save theme'}</Btn>
    </Row>
  </Modal>;
}

const label: Record<keyof Look, string> = { font: 'Font', weight: 'Weight', size: 'Size', caps: 'Caps', colour: 'Text colour', outline: 'Outline', glow: 'Glow', shadow: 'Shadow', box: 'Box', place: 'Placement', transition: 'Transition' };
export const show = (v: unknown) => typeof v === 'boolean' ? (v ? 'on' : 'off') : String(v);
export const changes = (lk: LookState) => (Object.keys(lk.over) as (keyof Look)[]).map(k => ({ k, name: label[k], from: show(lk.base[k]), to: show(lk.over[k]) }));

export function SongBanner({ lk, title = 'Morning Light' }: { lk: LookState; title?: string }) {
  return <Col gap={3} style={{ border: '2px dashed #111', padding: 6 }}>
    <Row center gap={4}><b className="wf-grow">FOR THIS SONG ONLY</b><Tag>{title}</Tag></Row>
    <Muted>Changes here do not touch the theme “{lk.theme}”. To change the theme for every song, use Edit… on the left.</Muted>
    {lk.edited > 0
      ? <Row wrap center gap={4}><Muted>Changed:</Muted>{changes(lk).map(c => <Tag key={c.k}>{c.name} {c.to}</Tag>)}<Spacer/><Btn small onClick={() => lk.reset()}>Reset all</Btn></Row>
      : <Muted>No changes. The song looks exactly like the theme.</Muted>}
  </Col>;
}

export function ThemeCard({ s, name, on, edited, onPick, onEdit, scale = 0.1 }: { s: Sheet; name: string; on: boolean; edited: number; onPick: () => void; onEdit: () => void; scale?: number }) {
  const t = themes.find(x => x.name === name)!;
  return <div className={on ? 'is-sel' : undefined} style={{ cursor: 'pointer', padding: 3 }} onClick={onPick}>
    <Slide look={t.look} text={s.slideText} name={name} scale={scale}/>
    <Row center gap={4}>
      {name === DEFAULT_THEME && <Tag>Default</Tag>}{t.mine && <Tag>Mine</Tag>}{on && edited > 0 && <Tag>+{edited} for this song</Tag>}
      <Spacer/><span onClick={e => { e.stopPropagation(); onEdit(); }}><Btn small>Edit…</Btn></span>
    </Row>
  </div>;
}
