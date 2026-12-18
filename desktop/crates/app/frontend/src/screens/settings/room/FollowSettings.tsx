import { useState } from 'react';
import { invoke } from '../../../api/tauri';
import type { Found, Run, RoomSettingsView } from './types';

type Props = { room: RoomSettingsView; run: Run };

const states = { off: 'Not following', connecting: 'Connecting', following: 'Following', waiting: 'Waiting for the service' };

export default function FollowSettings({ room, run }: Props) {
  const [address, setAddress] = useState('');
  const [code, setCode] = useState('');
  const [found, setFound] = useState<Found[] | null>(null);
  const [looking, setLooking] = useState(false);
  const look = async () => { setLooking(true); try { setFound((await invoke<Found[] | undefined>('room_discover')) ?? []); } finally { setLooking(false); } };
  const following = room.following;
  return <fieldset><legend>Follow another PALTO computer</legend>
    <small>A second computer, for a side room or an overflow screen, can copy what this one shows: the slide, black, logo, clears and the stage message. It uses its own copy of the service and its own media, so sync the library to both first.</small>
    {following ? <>
      <small>{following.enabled ? states[room.follow_state.state] : 'Paused'}: {following.name} ({following.address}). {room.follow_state.message ?? ''}</small>
      <label className="setting-check"><input type="checkbox" checked={following.enabled} onChange={e => void run('room_follow_set', { enabled: e.target.checked })}/>Follow {following.name}</label>
      <button onClick={() => void run('room_follow_forget')}>Forget this computer</button>
    </> : <>
      <small>On the other computer: Settings, Remote, allow the network, then Pair a device with the role of viewer. Type its address and the code here.</small>
      <button disabled={looking} onClick={() => void look()}>{looking ? 'Looking…' : 'Look for PALTO computers'}</button>
      {found && <ul className="remote-devices">{found.map(item => <li key={item.address}><span>{item.name}<small>{item.address}</small></span><button onClick={() => setAddress(item.address)}>Use</button></li>)}{!found.length && <li><small>None found. Check that both are on the same network and that network access is on there.</small></li>}</ul>}
      <label>Address<input aria-label="Address of the other computer" placeholder="192.168.1.20:8080" value={address} onChange={e => setAddress(e.target.value)}/></label>
      <label>Pairing code<input aria-label="Pairing code of the other computer" inputMode="numeric" maxLength={6} value={code} onChange={e => setCode(e.target.value)}/></label>
      <button disabled={!address.trim() || code.trim().length !== 6} onClick={() => void run('room_follow_pair', { address, code }).then(() => setCode(''))}>Pair and follow</button>
    </>}
  </fieldset>;
}
