import { useMemo, useState } from 'react';
import { newId, type EmphasisCue, type MediaFile } from '../../../api/models';
import { backgroundPath } from '../../../api/resolve';
import { withSongLook } from '../../../output/looks';
import { defaultOutputConfig, useOutputState } from '../../../output/outputState';
import { useThemeList } from '../../themes/useThemeList';
import type { SongState } from '../useSongState';
import CueListPanel from './CueListPanel';
import CueInspector from './CueInspector';
import CueStage from './CueStage';
import CueTimeline, { type Zoom } from './CueTimeline';
import { cueLabelOf, ordered, spots, stepsOf, type Step } from './steps';
import { usePlayer } from './usePlayer';
import { t } from '../../../i18n';

export default function GraphicsPage({ s, backgrounds }: { s: SongState; backgrounds: MediaFile[] }) {
  const [config] = useOutputState('config', defaultOutputConfig);
  const themes = useThemeList(s.setError);
  const steps = useMemo(() => stepsOf(s.parsed.sections, s.parsed.arrangement), [s.parsed]);
  const [at, setAt] = useState(0);
  const [line, setLine] = useState(0);
  const [selected, setSelected] = useState<string | null>(s.cues[0]?.id ?? null);
  const [zoom, setZoom] = useState<Zoom>('Slides');
  const step: Step | undefined = steps[Math.min(at, steps.length - 1)];
  const cues = ordered(s.cues, steps);
  const cue = s.cues.find(c => c.id === selected) ?? null;
  const theme = themes.find(t => t.id === cue?.themeId) ?? null;
  const player = usePlayer(cue, theme);
  const others = step ? s.cues.filter(c => c.id !== cue?.id && spots(c, steps).some(x => x.index === step.index)) : [];
  const change = (next: EmphasisCue) => s.setCues(s.cues.map(c => c.id === next.id ? next : c));
  const add = () => {
    const made: EmphasisCue = { id: newId(), themeId: themes[0]?.id ?? '', fields: {}, slide: 0 };
    s.setCues([...s.cues, made]);
    setSelected(made.id);
  };
  const select = (id: string) => {
    setSelected(id);
    const first = spots(s.cues.find(c => c.id === id)!, steps)[0];
    if (first) setAt(first.index);
  };
  const onCell = (target: Step, targetLine: number) => {
    setAt(target.index); setLine(targetLine);
    if (cue && !cue.sectionId) change({ ...cue, sectionId: target.section.id, slide: zoom === 'Sections' ? 0 : target.slide, unit: zoom === 'Sections' ? 'section' : zoom === 'Lines' ? 'line' : undefined, line: zoom === 'Lines' ? targetLine : undefined });
  };
  return <div className="song-page song-graphics">
    <div className="song-graphics-body">
      <CueListPanel cues={cues} sections={s.parsed.sections} selected={selected} onSelect={c => select(c.id)} onAdd={add}/>
      <CueStage step={step} background={backgroundPath(s.background || undefined, backgrounds)} config={withSongLook(config, s.look)} cue={cue} others={others} player={player}/>
      {cue ? <CueInspector key={cue.id} cue={cue} theme={theme} step={step} line={line} onChange={change} onDelete={() => { s.setCues(s.cues.filter(c => c.id !== cue.id)); setSelected(null); }} onError={s.setError}/>
        : <aside className="cue-inspector"><p className="empty-panel">{t("Pick a cue, or add one with “+ Cue”.")}</p></aside>}
    </div>
    <CueTimeline steps={steps} cues={s.cues} at={step?.index ?? -1} selected={selected} zoom={zoom} onZoom={setZoom} onCell={onCell} onSelect={select} placing={cue && !cue.sectionId ? cueLabelOf(cue) : undefined}/>
  </div>;
}
