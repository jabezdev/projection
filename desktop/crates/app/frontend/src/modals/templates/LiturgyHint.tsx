import { useState } from 'react';
import { describeDay, liturgicalDay } from '../../service/liturgy';

const KEY = 'palto.churchYear';
const read = () => { try { return localStorage.getItem(KEY) === '1'; } catch { return false; } };
const write = (on: boolean) => { try { localStorage.setItem(KEY, on ? '1' : '0'); } catch { return; } };

type Props = { when: string; onUse: (name: string) => void };

export default function LiturgyHint({ when, onUse }: Props) {
  const [on, setOn] = useState(read);
  const date = new Date(when);
  const day = Number.isNaN(date.getTime()) ? null : liturgicalDay(date);
  return <div className="wide liturgy-hint">
    <label className="setting-check"><input type="checkbox" checked={on} onChange={e => { setOn(e.target.checked); write(e.target.checked); }}/>Show the church year</label>
    {on && day && <span><small>{describeDay(day)}</small>{day.name && <button type="button" onClick={() => onUse(day.name!)}>Use as name</button>}</span>}
  </div>;
}
