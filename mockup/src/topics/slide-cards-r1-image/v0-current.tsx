import { Img } from '../../kit';
import { AirTag, Frame, Pair, Title } from '../_slide-cards/frame';

export const title = 'Current image';
export const idea = 'Today: title bar and one big tile up to 520 px wide; on air it gets a thick border and an “On air” badge in its corner.';

export default function Variant() {
  return <Frame><Pair render={(live, flip) => <>
    <Title>Welcome</Title>
    <div style={{ padding: '12px 16px', position: 'relative', width: 520 }}>
      <Img tally={live && 'air'} onClick={flip}/>
      <div style={{ position: 'absolute', top: 20, left: 24 }}><AirTag live={live}/></div>
    </div>
  </>}/></Frame>;
}
