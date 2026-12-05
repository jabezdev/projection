import type { ReactNode } from 'react';
import type { SessionItem } from '../../../api/models';
import type { Marks } from './types';

export default function ItemBar({ item, marks, children }: { item: SessionItem; marks: Marks; children?: ReactNode }) {
  return <header className="item-bar">
    <h3>{item.title || item.kind.kind}</h3>
    {marks.live !== null && <span className="item-live"><span className="lamp"/>Live</span>}
    {children && <div className="item-bar-tools">{children}</div>}
  </header>;
}
