import { useState } from 'react';
import { invoke, isTauri } from '../../../api/tauri';
import type { OutputConfig } from '../../../output/outputState';
import { useConfirm } from '../../../modals/confirm/ConfirmDialog';
import { listText, presetRange, PRESETS, type Preset, type Range } from './usageRange';
import { useUsageReport } from './useUsageReport';

type Props = { config: OutputConfig; update: (patch: Partial<OutputConfig>) => void };

const shown = (ms: number) => new Date(ms).toLocaleDateString();

export default function SongUsageTab({ config, update }: Props) {
  const [preset, setPreset] = useState<Preset | 'custom'>('last-month');
  const [range, setRange] = useState<Range>(() => presetRange('last-month', new Date()));
  const [onlyCcli, setOnlyCcli] = useState(true);
  const [message, setMessage] = useState('');
  const [confirmDialog, confirm] = useConfirm();
  const { report, error, setError, reload, bounds } = useUsageReport(range);
  const songs = report?.songs ?? [];
  const missing = songs.filter(song => !song.ccli).length;
  const listed = onlyCcli ? songs.filter(song => song.ccli) : songs;
  const pick = (next: Preset) => { setPreset(next); setRange(presetRange(next, new Date())); };
  const edit = (patch: Partial<Range>) => { setPreset('custom'); setRange({ ...range, ...patch }); };
  const run = async (work: () => Promise<void>) => { setMessage(''); try { await work(); } catch (e) { setError(String(e)); } };
  const save = () => run(async () => {
    if (!bounds) return;
    const path = await invoke<string | null>('export_song_usage', { fromMs: bounds[0], toMs: bounds[1], onlyCcli });
    if (path) setMessage(`Saved ${path}`);
  });
  const copy = () => run(async () => { await navigator.clipboard.writeText(listText(listed)); setMessage(`Copied ${listed.length} songs.`); });
  const clear = () => run(async () => {
    if (!bounds || !await confirm(`Remove the ${songs.length} songs logged from ${range.from} to ${range.to}? Do this after you have sent your report. It cannot be undone.`, 'Clear the log')) return;
    await invoke('clear_song_usage', { fromMs: bounds[0], toMs: bounds[1] });
    reload();
  });
  if (!isTauri()) return <div className="settings-fields usage-settings"><p>The song usage log is available in the desktop app.</p></div>;
  return <div className="settings-fields usage-settings">
    {confirmDialog}
    <fieldset className="usage-controls"><legend>Song usage log</legend>
      <label className="setting-check"><input type="checkbox" checked={config.logSongUsage} onChange={e => update({ logSongUsage: e.target.checked })}/>Log songs as they are sung</label>
      <small>A song counts once per service, after it has been on the projection for 15 seconds. Turn this off for rehearsals. The log stays on this computer.</small>
    </fieldset>
    <fieldset className="usage-period"><legend>Report</legend>
      <div className="usage-range">
        <label>Period<select aria-label="Period" value={preset} onChange={e => e.target.value !== 'custom' && pick(e.target.value as Preset)}>{PRESETS.map(([id, label]) => <option key={id} value={id}>{label}</option>)}{preset === 'custom' && <option value="custom">Custom</option>}</select></label>
        <label>From<input aria-label="From" type="date" value={range.from} onChange={e => edit({ from: e.target.value })}/></label>
        <label>To<input aria-label="To" type="date" value={range.to} onChange={e => edit({ to: e.target.value })}/></label>
      </div>
      {!bounds && <p role="alert" className="ui-error">Choose a start date that is not after the end date.</p>}
      {error && <p role="alert" className="ui-error">{error}</p>}
      {report && <small>{songs.length === 0 ? 'No songs were logged in this period.' : `${songs.length} songs in ${report.services} services.${missing ? ` ${missing} have no CCLI number, so CCLI cannot count them.` : ''}`}</small>}
      {songs.length > 0 && <table className="usage-table"><thead><tr><th>CCLI #</th><th>Song</th><th>Times</th><th>Last</th></tr></thead>
        <tbody>{songs.map(song => <tr key={song.songId} className={song.ccli ? undefined : 'is-missing'}><td>{song.ccli ?? 'None'}</td><td>{song.title}</td><td>{song.count}</td><td>{shown(song.lastMs)}</td></tr>)}</tbody></table>}
      <label className="setting-check"><input type="checkbox" checked={onlyCcli} onChange={e => setOnlyCcli(e.target.checked)}/>Only songs with a CCLI number in the file and the copied list</label>
      <div className="usage-actions">
        <button disabled={listed.length === 0} onClick={() => void save()}>Save as CSV…</button>
        <button disabled={listed.length === 0} onClick={() => void copy()}>Copy the list</button>
        <button disabled={songs.length === 0} onClick={() => void clear()}>Clear this period…</button>
      </div>
      {message && <small role="status">{message}</small>}
      <small>PALTO does not send reports for you. Enter the numbers and counts on CCLI's reporting page or upload the file there.</small>
    </fieldset>
  </div>;
}
