import { useState } from 'react';
import type { Run, RoomSettingsView } from './types';

type Props = { room: RoomSettingsView; run: Run };

const when = (ms: number) => new Date(ms).toLocaleString([], { weekday: 'short', hour: '2-digit', minute: '2-digit' });

export default function GuestLinks({ room, run }: Props) {
  const [label, setLabel] = useState('');
  const [hours, setHours] = useState('48');
  const [files, setFiles] = useState('5');
  return <fieldset><legend>Guest upload links</legend>
    <small>A guest speaker opens the link on any phone or computer and sends slides, pictures or a video, with no account. You look at each file in the Room window before it is used.</small>
    <label>Who is it for<input aria-label="Guest name" placeholder="e.g. Pastor Lee" maxLength={60} value={label} onChange={e => setLabel(e.target.value)}/></label>
    <label>Link works for (hours)<input aria-label="Hours the link works" inputMode="numeric" value={hours} onChange={e => setHours(e.target.value)}/></label>
    <label>Files it takes<input aria-label="Files the link takes" inputMode="numeric" value={files} onChange={e => setFiles(e.target.value)}/></label>
    <button disabled={!room.lan_enabled} onClick={() => void run('room_guest_create', { label, hours: Number(hours) || 48, maxFiles: Number(files) || 5 }).then(() => setLabel(''))}>Make a guest link</button>
    {!room.lan_enabled && <small>Turn on network access above first. Guests must be on this Wi-Fi.</small>}
    {room.guests.length > 0 && <ul className="remote-devices guest-links">{room.guests.map(guest => {
      const open = guest.open;
      return <li key={guest.id}>
        <span>{guest.label}<small>{open ? `Open until ${when(guest.expires_ms)}, ${guest.used} of ${guest.max_files} files used` : guest.used >= guest.max_files ? 'All files used' : 'Expired'}</small>
          {open && guest.url && <code className="remote-url">{guest.url}</code>}
          {open && guest.qr_svg && <details><summary><small>QR code</small></summary><div className="remote-qr" dangerouslySetInnerHTML={{ __html: guest.qr_svg }}/></details>}
        </span>
        <button onClick={() => void run('room_guest_revoke', { id: guest.id })}>{open ? 'Stop link' : 'Remove'}</button>
      </li>;
    })}</ul>}
  </fieldset>;
}
