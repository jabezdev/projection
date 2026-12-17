import { useState } from 'react';
import { newId, type EndSlideKind, type MediaFile } from '../../../api/models';
import { orderCodes } from '../../../song/sheet';
import type { SongState } from '../useSongState';
import MusicSection from './MusicSection';
import TimingSection from './TimingSection';

export default function SetupPage({ s, media }: { s: SongState; media: MediaFile[] }) {
  const audioFiles = media.filter(m => m.kind === 'audio');
  const [arrName, setArrName] = useState('');
  const titleOn = !!s.titleSlide?.enabled;
  const endOn = !!s.endSlide?.enabled;
  const endKind: EndSlideKind = s.endSlide?.kind ?? 'blank';

  const saveArrangement = () => {
    const trimmed = arrName.trim();
    if (!trimmed || !s.parsed.arrangement.length) return;
    s.setArrangements([...s.arrangements, { id: newId(), name: trimmed, sections: [...s.parsed.arrangement] }]);
    setArrName('');
  };

  return <div className="song-page song-setup">
    <div className="song-setup-col">
      <section className="song-setup-card">
        <header className="song-setup-head"><span className="label-text">Title and end slides</span></header>
        <label className="song-setup-check">
          <input type="checkbox" checked={titleOn} onChange={e => s.setTitleSlide(e.target.checked ? { enabled: true, subtitle: s.titleSlide?.subtitle, showCredits: s.titleSlide?.showCredits ?? true } : undefined)}/>
          <span>Show opening title slide</span>
        </label>
        {titleOn && <div className="song-setup-sub">
          <label className="song-field">Subtitle<input aria-label="Title slide subtitle" placeholder="Optional subtitle" value={s.titleSlide?.subtitle ?? ''} onChange={e => s.setTitleSlide({ enabled: true, subtitle: e.target.value, showCredits: s.titleSlide?.showCredits })}/></label>
          <label className="song-setup-check">
            <input type="checkbox" checked={!!s.titleSlide?.showCredits} onChange={e => s.setTitleSlide({ enabled: true, subtitle: s.titleSlide?.subtitle, showCredits: e.target.checked })}/>
            <span>Show authors and copyright caption</span>
          </label>
        </div>}
        <label className="song-setup-check">
          <input type="checkbox" checked={endOn} onChange={e => s.setEndSlide(e.target.checked ? { enabled: true, kind: endKind, text: s.endSlide?.text } : undefined)}/>
          <span>Show closing end slide</span>
        </label>
        {endOn && <div className="song-setup-sub">
          <label className="song-field">End slide style
            <select aria-label="End slide style" value={endKind} onChange={e => s.setEndSlide({ enabled: true, kind: e.target.value as EndSlideKind, text: s.endSlide?.text })}>
              <option value="blank">Blank slide (background only)</option>
              <option value="marker">End marker text</option>
              <option value="title">Song title and credits</option>
            </select>
          </label>
          {endKind === 'marker' && <label className="song-field">End marker<input aria-label="End marker" placeholder="* * *" value={s.endSlide?.text ?? ''} onChange={e => s.setEndSlide({ enabled: true, kind: 'marker', text: e.target.value })}/></label>}
        </div>}
      </section>

      <section className="song-setup-card">
        <header className="song-setup-head"><span className="label-text">Named arrangements</span></header>
        <label className="song-setup-check">
          <input type="checkbox" checked={s.autoChorus} onChange={e => s.setAutoChorus(e.target.checked)}/>
          <span>Repeat primary chorus after each verse automatically</span>
        </label>
        <div className="song-setup-add-row">
          <input aria-label="New arrangement name" placeholder="Save current order as… (e.g. Short)" value={arrName} onChange={e => setArrName(e.target.value)} onKeyDown={e => { if (e.key === 'Enter') { e.preventDefault(); saveArrangement(); } }}/>
          <button disabled={!arrName.trim() || !s.parsed.arrangement.length} onClick={saveArrangement}>Save</button>
        </div>
        {s.arrangements.map(arr => <div key={arr.id} className="song-arr-row">
          <div>
            <strong>{arr.name}</strong>
            <small>{orderCodes(s.parsed.sections, arr.sections) || 'Empty'}</small>
          </div>
          <div className="song-setup-actions">
            <button onClick={() => s.setOrder(arr.sections)}>Load</button>
            <button onClick={() => s.setArrangements(s.arrangements.filter(a => a.id !== arr.id))}>Remove</button>
          </div>
        </div>)}
      </section>
    </div>

    <div className="song-setup-col">
      <MusicSection s={s}/>
      <section className="song-setup-card">
        <header className="song-setup-head"><span className="label-text">Attached audio</span></header>
        <label className="song-field">Backing track
          <select aria-label="Backing track" value={s.audio?.mediaId ?? ''} onChange={e => {
            const mediaId = e.target.value;
            if (!mediaId) s.setAudio(undefined);
            else s.setAudio({ mediaId, autoplay: s.audio?.autoplay ?? false, looping: s.audio?.looping ?? false, volume: s.audio?.volume ?? 100, followLyrics: s.audio?.followLyrics ?? true });
          }}>
            <option value="">None</option>
            {audioFiles.map(file => <option key={file.id} value={file.id}>{file.title}</option>)}
          </select>
        </label>
        {!audioFiles.length && <p className="field-hint">Import an audio file in the Library to attach a backing track.</p>}
        {s.audio?.mediaId && <div className="song-setup-sub">
          <label className="song-setup-check">
            <input type="checkbox" checked={!!s.audio.autoplay} onChange={e => s.setAudio({ ...s.audio!, autoplay: e.target.checked })}/>
            <span>Start automatically when this song goes live</span>
          </label>
          <label className="song-setup-check">
            <input type="checkbox" checked={!!s.audio.looping} onChange={e => s.setAudio({ ...s.audio!, looping: e.target.checked })}/>
            <span>Loop audio</span>
          </label>
          <label className="song-setup-check">
            <input type="checkbox" checked={!!s.audio.followLyrics} onChange={e => s.setAudio({ ...s.audio!, followLyrics: e.target.checked })}/>
            <span>Advance timed lyrics with audio playback</span>
          </label>
          <label className="song-field">Track volume ({s.audio.volume ?? 100}%)
            <input type="range" min={0} max={100} value={s.audio.volume ?? 100} onChange={e => s.setAudio({ ...s.audio!, volume: Number(e.target.value) })}/>
          </label>
        </div>}
      </section>
      <TimingSection s={s}/>
    </div>
  </div>;
}
