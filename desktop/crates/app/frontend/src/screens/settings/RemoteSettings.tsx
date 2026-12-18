import { useCallback, useEffect, useState } from 'react';
import { invoke } from '../../api/tauri';
import { t, tp } from '../../i18n';

type RemoteStatus = {
  lan_enabled: boolean; port: number; listening: boolean; error: string | null; remote_clients: number;
  name_url: string; address_urls: string[]; qr_svg: string | null;
  pairing_code: string | null; pairing_seconds_left: number;
  devices: { id: string; name: string; paired_ms: number; last_seen_ms: number }[];
  osc: { enabled: boolean; port: number; allowed: string[]; listening: boolean; error: string | null; last: [string, string, number, boolean] | null };
  feed: { enabled: boolean; name: string; clients: string[] };
};
type Settings = { lan_enabled: boolean; feed_enabled: boolean; port: number; osc_enabled: boolean; osc_port: number; osc_allowed: string[] };

const settingsOf = (s: RemoteStatus): Settings => ({ lan_enabled: s.lan_enabled, feed_enabled: s.feed.enabled, port: s.port, osc_enabled: s.osc.enabled, osc_port: s.osc.port, osc_allowed: s.osc.allowed });
const OSC_ADDRESSES = ['next', 'previous', 'next_item', 'previous_item', 'live', 'black', 'clear', 'logo', 'play_pause', 'stop'].map(name => `/palto/${name}`).join(', ');
const ago = (ms: number) => ms < 60_000 ? t("{n} s ago", { n: Math.round(ms / 1000) }) : ms < 3_600_000 ? t("{n} min ago", { n: Math.round(ms / 60_000) }) : t("{n} h ago", { n: Math.round(ms / 3_600_000) });

export default function RemoteSettings() {
  const [status, setStatus] = useState<RemoteStatus | null>(null);
  const [loadedAt, setLoadedAt] = useState(0);
  const [port, setPort] = useState('');
  const [oscPort, setOscPort] = useState('');
  const [allowed, setAllowed] = useState('');
  const [error, setError] = useState('');
  const load = useCallback(() => invoke<RemoteStatus>('get_remote_status').then(s => { setStatus(s); setLoadedAt(Date.now()); return s; }), []);
  useEffect(() => {
    void load().then(s => { setPort(String(s.port)); setOscPort(String(s.osc.port)); setAllowed(s.osc.allowed.join('\n')); }).catch(e => setError(String(e)));
    const timer = window.setInterval(() => void load().catch(() => {}), 1000);
    return () => window.clearInterval(timer);
  }, [load]);
  if (!status) return <div className="settings-fields"><p>{t("Loading…")}</p>{error && <p role="alert" className="ui-error">{error}</p>}</div>;

  const save = async (patch: Partial<Settings>) => {
    setError('');
    try { await invoke('set_remote_settings', { settings: { ...settingsOf(status), ...patch } }); await load(); }
    catch (e) { setError(String(e)); }
  };
  const run = (command: string, args?: Record<string, unknown>) => void invoke(command, args).then(load).catch(e => setError(String(e)));
  const last = status.osc.last;
  return <div className="settings-fields remote-settings">
    {error && <p role="alert" className="ui-error">{error}</p>}
    <fieldset><legend>{t("Network access")}</legend>
      <label className="setting-check"><input type="checkbox" checked={status.lan_enabled} onChange={e => void save({ lan_enabled: e.target.checked })}/>{t("Allow phones and other computers on this network")}</label>
      <label>{t("Port")}<input aria-label={t("Remote port")} inputMode="numeric" value={port} onChange={e => setPort(e.target.value)} onBlur={() => { if (Number(port) !== status.port) void save({ port: Number(port) }); }}/></label>
      <small>{status.error ?? (!status.lan_enabled ? t("Off: only programs on this computer can connect.") : status.listening ? `${status.remote_clients ? tp(status.remote_clients, "On. {n} device connected. Devices must be paired first.", "On. {n} devices connected. Devices must be paired first.") : t("On. No devices connected. Devices must be paired first.")}` : t("Starting…"))}</small>
      {status.lan_enabled && <small>{t("If phones cannot connect, check that Windows treats this network as Private (Settings → Network → Properties).")}</small>}
    </fieldset>
    {status.lan_enabled && <fieldset><legend>{t("Phone remote")}</legend>
      <small>{t("Open this on the phone (same Wi-Fi):")}</small>
      <code className="remote-url">{status.name_url}</code>
      {status.address_urls[0] && <code className="remote-url">{status.address_urls[0]}</code>}
      {status.address_urls.length > 1 && <details><summary><small>{t("Other addresses ({v})", { v: status.address_urls.length - 1 })}</small></summary>{status.address_urls.slice(1).map(url => <code key={url} className="remote-url">{url}</code>)}</details>}
      {status.qr_svg && <div className="remote-qr" aria-label={t("QR code for {v}", { v: status.address_urls[0] })} dangerouslySetInnerHTML={{ __html: status.qr_svg }}/>}
      <small>{t("Scan the code with the phone's camera. Some phones do not open palto.local addresses; use the numbered address then.")}</small>
    </fieldset>}
    {status.lan_enabled && <fieldset><legend>{t("Pairing")}</legend>
      {status.pairing_code
        ? <><div className="pairing-code" aria-label={t("Pairing code")}>{status.pairing_code}</div><small>{tp(Math.ceil(status.pairing_seconds_left / 60), "Enter this code on the device. It works for {n} more minute.", "Enter this code on the device. It works for {n} more minutes.")}</small><button onClick={() => run('stop_pairing')}>{t("Stop pairing")}</button></>
        : <><button onClick={() => run('start_pairing')}>{t("Pair a device")}</button><small>{t("Shows a code for 5 minutes. Each device pairs once and is remembered.")}</small></>}
      {status.devices.length > 0 && <ul className="remote-devices">{status.devices.map(d => <li key={d.id}><span>{d.name}<small>{t("Last used {v}", { v: ago(Math.max(0, loadedAt - d.last_seen_ms)) })}</small></span><button onClick={() => run('remove_remote_device', { id: d.id })}>{t("Remove")}</button></li>)}</ul>}
    </fieldset>}
    <fieldset><legend>{t("OBS (livestream computer)")}</legend>
      <label className="setting-check"><input type="checkbox" checked={status.feed.enabled} onChange={e => void save({ feed_enabled: e.target.checked })}/>{t("Share lyrics with OBS on this network")}</label>
      <small>{t("Install the PALTO plugin in OBS, then add a PALTO Lyrics, Song Info or Section source. OBS finds this computer as “{name}”. It only reads what is on screen and cannot control PALTO.", { name: status.feed.name })}</small>
      {status.feed.enabled && <small>{status.feed.clients.length ? t("Connected: {clients}.", { clients: status.feed.clients.map(ip => t("OBS on {ip}", { ip })).join(', ') }) : t("No OBS connected.")}</small>}
    </fieldset>
    <fieldset><legend>{t("OSC (Companion and controllers)")}</legend>
      <label className="setting-check"><input type="checkbox" checked={status.osc.enabled} onChange={e => void save({ osc_enabled: e.target.checked })}/>{t("Accept OSC messages")}</label>
      <fieldset className="setting-group" disabled={!status.osc.enabled}>
        <label>{t("UDP port")}<input aria-label={t("OSC port")} inputMode="numeric" value={oscPort} onChange={e => setOscPort(e.target.value)} onBlur={() => { if (Number(oscPort) !== status.osc.port) void save({ osc_port: Number(oscPort) }); }}/></label>
        <label>{t("Other computers allowed to send (IP addresses, one per line)")}<textarea aria-label={t("OSC allowed computers")} rows={3} value={allowed} onChange={e => setAllowed(e.target.value)} onBlur={() => void save({ osc_allowed: allowed.split(/\s+/).filter(Boolean) })}/></label>
        <small>{t("Send")} <code>{OSC_ADDRESSES}</code>{t(". A value of 0 (a button release) is ignored. This computer can always send; other computers need LAN access on and their address listed.")}</small>
        <small>{status.osc.error ?? (status.osc.enabled ? (last ? t(last[3] ? "Last message: {message} from {from}, {ago} (ignored: not on the allowed list)." : "Last message: {message} from {from}, {ago}.", { message: last[1], from: last[0], ago: ago(last[2]) }) : t("No messages yet.")) : '')}</small>
      </fieldset>
    </fieldset>
  </div>;
}
