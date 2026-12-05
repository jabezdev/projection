import type { CSSProperties } from 'react';
import type { EmphasisCue } from '../../../api/models';
import { SlidePreview } from '../../../song/SlidePreview';
import type { OutputConfig } from '../../../output/outputState';
import type { Envelope } from '../../../song/cueEffects';
import { cueLabelOf, type Step } from './steps';
import type { Player } from './usePlayer';

type Props = { step?: Step; background: string; config: OutputConfig; cue: EmphasisCue | null; others: EmphasisCue[]; player: Player };

const style = (env: Envelope | null): CSSProperties => env ? { opacity: env.opacity, transform: `translate(${env.dx * 100}%, ${env.dy * 100}%) scale(${env.scale})` } : {};

export default function CueStage({ step, background, config, cue, others, player }: Props) {
  const p = player;
  const parts: [typeof p.phase, string][] = [['in', 'In'], ['hold', 'Hold'], ['out', 'Out']];
  const total = parts.reduce((n, [ph]) => n + Math.max(p.lengths[ph], 0.3), 0);
  return <section className="cue-stage">
    <div className="cue-stage-screen">
      <SlidePreview text="" background={background} config={config}/>
      {others.map(o => <span key={o.id} className="cue-stage-other">{cueLabelOf(o)}</span>)}
      {cue && p.phase !== 'off' && (p.image
        ? <img className="cue-stage-graphic" src={p.image} alt="" style={style(p.env)} draggable={false}/>
        : <span className="cue-stage-graphic is-text" style={style(p.env)}>{cueLabelOf(cue)}</span>)}
      <div className="cue-stage-lyrics"><SlidePreview text={step?.text ?? ''} background="" config={config}/></div>
    </div>
    {cue && <>
      <div className="cue-player" role="group" aria-label="Preview the graphic">
        <button title="Reset: graphic off" aria-label="Reset" onClick={p.reset}>⏮</button>
        {p.playing ? <button className="primary-action" onClick={p.pause}>⏸ Pause</button> : <button className="primary-action" onClick={p.play}>▶ Play</button>}
        {parts.map(([ph, label]) => <button key={ph} aria-pressed={p.phase === ph} onClick={() => p.jump(ph)}>{label}</button>)}
        <button aria-pressed={p.loop} onClick={p.toggleLoop}>⟲ Loop</button>
        <small>{p.phase === 'off' ? 'Off screen' : `${p.phase === 'in' ? 'In' : p.phase === 'hold' ? 'Hold' : 'Out'} ${p.t.toFixed(1)}s of ${p.len.toFixed(1)}s`}</small>
      </div>
      <div className="cue-phase-bar">{parts.map(([ph, label]) => {
        const effect = cue.effects?.[ph as 'in' | 'hold' | 'out'];
        return <button key={ph} aria-pressed={p.phase === ph} style={{ flexGrow: Math.max(p.lengths[ph], 0.3) / total }} onClick={() => p.jump(ph)}>
          <b>{label}: {effect ? effect.kind : 'theme’s own'}</b><small>{ph === 'hold' && !cue.autoOutMs ? 'until taken out' : `${p.lengths[ph].toFixed(1)}s`}</small>
          {p.phase === ph && <i style={{ left: `${Math.min(100, (p.t / Math.max(p.len, 0.01)) * 100)}%` }}/>}
        </button>;
      })}</div>
    </>}
  </section>;
}
