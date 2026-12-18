import { useState } from 'react';
import type { MediaFile } from '../../../api/models';
import { backgroundPath } from '../../../api/resolve';
import { sectionCode, slides } from '../../../song/song';
import { SlidePreview } from '../../../song/SlidePreview';
import { changesFrom, lookOf, withSongLook } from '../../../output/looks';
import type { OutputConfig } from '../../../output/outputState';
import LookCard from '../../looks/LookCard';
import LookEditor from '../../looks/LookEditor';
import LookFields from '../../looks/LookFields';
import { useLooks } from '../../looks/useLooks';
import type { SongState } from '../useSongState';
import { t, tp } from '../../../i18n';

export default function LookPage({ s, backgrounds }: { s: SongState; backgrounds: MediaFile[] }) {
  const looks = useLooks();
  const [editing, setEditing] = useState<{ id: string | null; from?: OutputConfig } | null>(null);
  const [at, setAt] = useState(0);
  const steps = s.parsed.arrangement.flatMap(id => { const section = s.parsed.sections.find(x => x.id === id); return section ? slides(section).map((text, slide) => ({ section, slide, text })) : []; });
  const current = steps[Math.min(at, Math.max(0, steps.length - 1))];
  const background = backgroundPath(s.background || undefined, backgrounds);
  const chosen = lookOf(looks.config, s.look.id);
  const lookBase = withSongLook(looks.config, { id: chosen?.id });
  const styled = withSongLook(looks.config, s.look);
  const changes = Object.keys(s.look.changes ?? {}).length;
  const restyle = (patch: Partial<OutputConfig>) => s.setLook({ ...s.look, changes: changesFrom({ ...styled, ...patch }, lookBase) });
  const pick = (id: string) => s.setLook({ ...s.look, id });
  const intoLook = () => { if (chosen) void looks.saveLook({ ...chosen, changes: changesFrom(styled, looks.config) }).then(() => s.setLook({ id: chosen.id })); };
  return <div className="song-page song-look">
    <aside className="song-look-gallery">
      <div className="song-look-gallery-head"><span className="label-text">{t("Looks")}</span><button onClick={() => setEditing({ id: null, from: lookBase })}>{t("+ New")}</button></div>
      {looks.looks.map(look => <LookCard key={look.id} look={look} config={looks.config} text={current?.text ?? ''} background={background} selected={chosen?.id === look.id} isDefault={looks.defaultLook === look.id} onPick={() => pick(look.id)} onEdit={() => setEditing({ id: look.id })}/>)}
      <p className="field-hint">{t("Hover a look and press Edit to change it for every song. Settings picks the default look.")}</p>
    </aside>
    <section className="song-look-stage">
      <SlidePreview text={current?.text ?? ''} background={background} config={styled}/>
      <div className="song-look-strip">{steps.slice(0, 8).map((step, i) => <button key={i} aria-pressed={step === current} onClick={() => setAt(i)}><SlidePreview text={step.text} background={background} config={styled}/><small>{sectionCode(step.section)} {step.slide + 1}</small></button>)}</div>
    </section>
    <aside className="song-look-panel">
      <header><span className="label-text">{t("Styling")}</span><span className="song-look-scope">{t("this song only")}</span></header>
      <div className="song-look-fields"><LookFields config={styled} base={lookBase} baseLabel={t("Look “{name}”", { name: chosen?.name ?? t("Settings") })} onChange={restyle}/></div>
      <footer>
        <small>{changes ? tp(changes, "{n} setting differs from “{name}”", "{n} settings differ from “{name}”", { name: chosen?.name }) : t("Same as “{name}”", { name: chosen?.name ?? t("Settings") })}</small>
        <div className="seam-row"><button disabled={!changes} onClick={() => s.setLook({ id: s.look.id })}>{t("Reset to look")}</button><button disabled={!changes || !chosen} onClick={intoLook}>{t("Save into “{name}”", { name: chosen?.name })}</button></div>
        <button onClick={() => setEditing({ id: null, from: styled })}>{t("Save as new look…")}</button>
      </footer>
    </aside>
    {editing && <LookEditor looks={looks} id={editing.id} startFrom={editing.from} sample={current?.text} background={background} onClose={saved => { if (saved && editing.id === null) s.setLook({ id: saved }); setEditing(null); }}/>}
  </div>;
}
