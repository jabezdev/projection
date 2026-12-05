import { useState, type ReactNode } from 'react';
import { Btn, Col, Field, Modal, Muted, Pop, Row, Screen, Box, Segmented, Select, Spacer, Tabs, Tag, Toggle } from '../../kit';
import type { Sheet } from '../song-editor-r2/shell';
import { DEFAULT_THEME, fonts, Slide, themes, useLook, type Look, type LookState } from '../_song-editor-r4/shell';

export { DEFAULT_THEME, Slide, themes, useLook, type Look, type LookState };

export const slideName = (code?: string, slide = 0) => `${code ?? ''} slide ${slide + 1}`;

export function Editor({ s, page, children }: { s: Sheet; page: 'Words' | 'Look' | 'Graphics'; children: ReactNode }) {
  return <Screen><Box grow style={{ margin: 16 }}>
    <Row center gap={6} style={{ borderBottom: '1.5px solid #111', paddingBottom: 6 }}>
      <b>Morning Light</b><Muted>{s.parts.length} parts, {s.strip.length} slides</Muted><Spacer/>
      <Tabs tabs={['Words', 'Look', 'Graphics']} active={page} onChange={() => {}}/>
      <Pop label="Credits ▾" right><Field label="Authors" value="A. Rivera"/><Field label="CCLI" value="7012345"/><Field label="Key" value="G"/><Field label="Copyright" value="© 2021 Open Hands Music"/></Pop>
      <Btn small title="Undo">↶</Btn><Btn small title="Redo">↷</Btn><Btn>Cancel</Btn><Btn on>Save song</Btn>
    </Row>
    {children}
  </Box></Screen>;
}

const name: Record<keyof Look, string> = { font: 'Font', weight: 'Weight', size: 'Size', caps: 'Caps', colour: 'Text colour', outline: 'Outline', glow: 'Glow', shadow: 'Shadow', box: 'Box', place: 'Placement', transition: 'Transition' };
const show = (v: unknown) => typeof v === 'boolean' ? (v ? 'on' : 'off') : String(v);

function Item({ lk, k, was, children }: { lk: LookState; k: keyof Look; was: string; children: ReactNode }) {
  const mine = k in lk.over;
  return <Col gap={1}>
    {children}
    {mine && <Row center gap={4}><Muted>{was}: {show(lk.base[k])}</Muted><Spacer/><Btn small title="Back to the theme value" onClick={() => lk.reset(k)}>↺</Btn></Row>}
  </Col>;
}

export function SongStyle({ lk, footer = true, tag = 'this song only', was }: { lk: LookState; footer?: boolean; tag?: string; was?: string }) {
  const w = was ?? `Theme “${lk.theme}”`;
  const { look: l, set } = lk;
  const b = (k: keyof Look) => k in lk.over ? <b>{name[k]}</b> : name[k];
  return <Col grow gap={6}>
    <Row center gap={4}><b className="wf-grow">Styling</b><Tag>{tag}</Tag></Row>
    <Col grow scroll gap={6}>
      <Item lk={lk} was={w} k="font"><Select label={name.font} options={fonts} value={l.font} onChange={v => set('font', v)}/></Item>
      <Item lk={lk} was={w} k="weight"><Row center gap={4}><Muted>{b('weight')}</Muted><Segmented options={['Regular', 'Bold']} value={l.weight} onChange={v => set('weight', v)}/></Row></Item>
      <Item lk={lk} was={w} k="size"><Row center gap={4}><Muted>{b('size')}</Muted><Btn small onClick={() => set('size', l.size - 4)}>−</Btn><b>{l.size}</b><Btn small onClick={() => set('size', l.size + 4)}>+</Btn></Row></Item>
      <Item lk={lk} was={w} k="caps"><Toggle label={b('caps')} on={l.caps} onChange={v => set('caps', v)}/></Item>
      <Item lk={lk} was={w} k="colour"><Select label={name.colour} options={['White', 'Cream', 'Yellow', 'Black']} value={l.colour} onChange={v => set('colour', v)}/></Item>
      {(['outline', 'glow', 'shadow', 'box'] as const).map(k => <Item key={k} lk={lk} was={w} k={k}><Toggle label={b(k)} on={l[k]} onChange={v => set(k, v)}/></Item>)}
      <Item lk={lk} was={w} k="place"><Row center gap={4}><Muted>{b('place')}</Muted><Segmented options={['Top', 'Middle', 'Lower']} value={l.place} onChange={v => set('place', v)}/></Row></Item>
      <Item lk={lk} was={w} k="transition"><Row center gap={4}><Muted>{b('transition')}</Muted><Segmented options={['Cut', 'Fade', 'Slide']} value={l.transition} onChange={v => set('transition', v)}/></Row></Item>
    </Col>
    {footer && <Col gap={4} style={{ borderTop: '1.5px solid #111', paddingTop: 6 }}>
      <Muted>{lk.edited ? `${lk.edited} setting${lk.edited > 1 ? 's' : ''} differ from “${lk.theme}”` : `Same as “${lk.theme}”`}</Muted>
      <Row gap={4}><Btn small grow disabled={!lk.edited} onClick={() => lk.reset()}>Reset to theme</Btn><Btn small grow disabled={!lk.edited}>Save into “{lk.theme}”</Btn></Row>
      <Btn small>Save as new theme…</Btn>
    </Col>}
  </Col>;
}

export function ThemeCard({ s, theme, on, onPick, onEdit }: { s: Sheet; theme: string; on: boolean; onPick: () => void; onEdit: () => void }) {
  const [hover, setHover] = useState(false);
  const t = themes.find(x => x.name === theme)!;
  return <div className={on ? 'is-sel' : undefined} style={{ cursor: 'pointer', padding: 3, position: 'relative' }} onClick={onPick} onMouseEnter={() => setHover(true)} onMouseLeave={() => setHover(false)}>
    <Slide look={t.look} text={s.slideText} name={theme} scale={0.1}/>
    <div style={{ position: 'absolute', top: 7, right: 7, zIndex: 3, display: 'flex', gap: 3 }}>{t.name === DEFAULT_THEME && <Tag>Default</Tag>}{t.mine && <Tag>Mine</Tag>}</div>
    {(hover || on) && <div style={{ position: 'absolute', bottom: 8, right: 8, zIndex: 3 }} onClick={e => { e.stopPropagation(); onEdit(); }}><Btn small>✎ Edit</Btn></div>}
  </div>;
}

export function ThemeEditor({ s, theme, onClose }: { s: Sheet; theme: string | null; onClose: () => void }) {
  const isNew = theme === '+new';
  const lk = useLook(theme && !isNew ? theme : 'Clean', {});
  if (theme === null) return null;
  return <Modal open onClose={onClose} title={isNew ? 'New theme' : `Theme editor: ${theme}`} w={1100}>
    <Row center gap={6}><Field label="Theme name" value={isNew ? 'My theme' : theme}/><Muted>{isNew ? 'Starts from “Clean”.' : 'Used by 14 songs. Saving changes every song that uses it, except settings a song changed for itself.'}</Muted></Row>
    <Row gap={12}>
      <Col grow gap={6}>
        <Slide look={lk.look} text={s.slideText} scale={0.3}/>
        <Row gap={4}>{s.strip.slice(0, 5).map((x, i) => <div key={i} style={{ flex: 1 }}><Slide look={lk.look} text={x.text} name={`${x.code} ${x.slide + 1}`} scale={0.06}/></div>)}</Row>
      </Col>
      <Col w={300} style={{ maxHeight: 470 }}><SongStyle lk={lk} footer={false} tag="every song using it" was="Saved"/></Col>
    </Row>
    <Row gap={4}>
      {!isNew && <><Btn small>Duplicate</Btn><Btn small disabled={theme === DEFAULT_THEME}>Delete</Btn><Btn small>Make default</Btn></>}
      <Spacer/><Btn onClick={onClose}>Cancel</Btn>{!isNew && <Btn small>Save as new…</Btn>}<Btn on onClick={onClose}>{isNew ? 'Create theme' : 'Save theme'}</Btn>
    </Row>
  </Modal>;
}
