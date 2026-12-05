import { Img, Row } from '../../kit';
import { AirTag, Frame, Pair } from '../_slide-cards/frame';

export const title = 'Wide banner';
export const idea = 'No title bar: the image itself is the card, full column width but cropped to a short strip, with its title and on-air label laid over it. The image is the heading.';

export default function Variant() {
  return <Frame><Pair render={(live, flip) =>
    <div style={{ position: 'relative', padding: '6px 0' }}>
      <Img ratio="4 / 1" tally={live && 'air'} onClick={flip}/>
      <Row center gap={6} style={{ position: 'absolute', left: 10, bottom: 14, padding: '2px 6px', background: 'var(--paper)', border: '1px solid var(--ink)' }}>
        <b>Welcome</b><AirTag live={live}/>
      </Row>
    </div>}/></Frame>;
}
