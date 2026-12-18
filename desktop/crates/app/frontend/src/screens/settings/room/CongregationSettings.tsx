import type { Run, RoomSettingsView } from './types';

type Props = { room: RoomSettingsView; run: Run };

export default function CongregationSettings({ room, run }: Props) {
  return <fieldset><legend>Congregation view</legend>
    <label className="setting-check"><input type="checkbox" checked={room.congregation} disabled={!room.lan_enabled} onChange={e => void run('room_set_congregation', { enabled: e.target.checked })}/>Let people follow the words on their own phones</label>
    {!room.lan_enabled && <small>Turn on network access above first.</small>}
    {room.congregation && room.lan_enabled && <>
      <small>People scan this code or open the address, with no app and no pairing. They see only what is on the projector, and nothing while it is black, showing the logo or clearing the text.</small>
      {room.urls[0] && <code className="remote-url">{room.urls[0]}</code>}
      {room.name_url && <code className="remote-url">{room.name_url}</code>}
      {room.qr_svg && <div className="remote-qr" aria-label="QR code for the congregation view" dangerouslySetInnerHTML={{ __html: room.qr_svg }}/>}
      <small>Print or show the code on a slide. Making a new link stops the old code from working. Polls and questions for the congregation are in the Room window. Song licences may limit showing lyrics on personal devices, so check yours.</small>
      <button onClick={() => void run('room_renew_key')}>Make a new link</button>
    </>}
  </fieldset>;
}
