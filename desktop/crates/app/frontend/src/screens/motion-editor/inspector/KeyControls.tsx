import type { Prop } from '../../../api/motion';
import { Glyph } from '../glyphs';
import { isKeys, keyIndexAt, toggleAnimated, withKey, withoutKey } from './props';
import { t } from '../../../i18n';

type Props = { prop: Prop<unknown>; time: number; value: unknown; commit(p: Prop<unknown>): void; select(i: number): void };

export function KeyControls({ prop, time, value, commit, select }: Props) {
  const keys = isKeys(prop);
  const atKey = keyIndexAt(prop, time);
  const at = `${time.toFixed(2)}s`;
  const nav = (dir: 1 | -1) => {
    if (!keys) return;
    const list = prop.map((k, i) => ({ t: k.t, i }));
    const hit = dir > 0 ? list.find((k) => k.t > time + 1e-3) : [...list].reverse().find((k) => k.t < time - 1e-3);
    if (hit) select(hit.i);
  };
  const toggle = () => {
    if (!keys) commit(toggleAnimated(prop, time));
    else if (atKey >= 0) commit(withoutKey(prop, atKey));
    else commit(withKey(prop, time, value));
  };
  return (
    <span className={`prop-keys${keys ? ' on' : ''}`} onClick={(e) => e.stopPropagation()}>
      <button className="prop-nav" disabled={!keys} title={t("Previous keyframe")} onClick={() => nav(-1)}><Glyph name="left" size={12}/></button>
      <button className={`prop-key${atKey >= 0 ? ' at' : ''}`} title={atKey >= 0 ? t("Remove keyframe at {at}", { at }) : t("Add keyframe at {at}", { at })} onClick={toggle}><Glyph name="key" size={12} filled={atKey >= 0}/></button>
      <button className="prop-nav" disabled={!keys} title={t("Next keyframe")} onClick={() => nav(1)}><Glyph name="right" size={12}/></button>
    </span>
  );
}
