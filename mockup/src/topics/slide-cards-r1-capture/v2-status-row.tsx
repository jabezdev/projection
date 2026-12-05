import { Img, Muted, Tag, tallyClass } from '../../kit';
import { Frame, Pair } from '../_slide-cards/frame';

export const title = 'Status row';
export const idea = 'A compact row with a small live picture, the source name, and a status word that changes (Ready, Live, No signal). The row is as tall as two lyric lines; problems are the loudest thing on it.';

export default function Variant() {
  return <Frame><Pair render={(live, flip) => <>
    <button className={`wf-list-item${tallyClass(live && 'air')}`} style={{ marginTop: 0, borderWidth: '0 0 1px 0', padding: '6px 12px' }} onClick={flip}>
      <Img w={96}/><b className="wf-grow">Zoom call</b><Muted>window</Muted><Tag>{live ? '● Live' : '○ Ready'}</Tag>
    </button>
    {live && <button className="wf-list-item" style={{ marginTop: 0, borderWidth: '0 0 1px 0', padding: '6px 12px' }}>
      <Img w={96}/><b className="wf-grow">Laptop HDMI</b><Muted>screen</Muted><b style={{ border: '2px solid var(--ink)', padding: '0 6px' }}>⚠ No signal</b>
    </button>}
  </>}/></Frame>;
}
