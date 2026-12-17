import type { SongState } from '../useSongState';

const METERS = ['4/4', '3/4', '2/4', '6/8', '12/8'];

export default function MusicSection({ s }: { s: SongState }) {
  const music = s.music ?? {};
  const set = (patch: Partial<typeof music>) => s.setMusic({ ...music, ...patch });
  return <section className="song-setup-card">
    <header className="song-setup-head"><span className="label-text">Key and tempo</span></header>
    <div className="song-setup-pair">
      <label className="song-field">Key<input aria-label="Song key" placeholder="G" value={s.key} onChange={e => s.setKey(e.target.value)}/></label>
      <label className="song-field">Capo
        <select aria-label="Capo" value={music.capo ?? 0} onChange={e => set({ capo: Number(e.target.value) || undefined })}>
          <option value={0}>No capo</option>
          {Array.from({ length: 11 }, (_, i) => i + 1).map(fret => <option key={fret} value={fret}>Fret {fret}</option>)}
        </select>
      </label>
    </div>
    <div className="song-setup-pair">
      <label className="song-field">Tempo (BPM)<input aria-label="Tempo in beats per minute" type="number" min={30} max={300} placeholder="72" value={music.bpm ?? ''} onChange={e => set({ bpm: e.target.value ? Math.max(30, Math.min(300, Math.round(Number(e.target.value)))) : undefined })}/></label>
      <label className="song-field">Time signature
        <select aria-label="Time signature" value={music.meter ?? ''} onChange={e => set({ meter: e.target.value || undefined })}>
          <option value="">4/4</option>
          {METERS.filter(m => m !== '4/4').map(m => <option key={m} value={m}>{m}</option>)}
        </select>
      </label>
    </div>
    <p className="field-hint">Chords are written in this key. The key for a service, the capo shapes and Nashville numbers are worked out from it.</p>
  </section>;
}
