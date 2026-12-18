import { useEffect, useState } from 'react';
import { invoke } from '../../../api/tauri';
import { useConfirm } from '../../../modals/confirm/ConfirmDialog';

type Profile = { id: string; name: string; current: boolean; is_default: boolean };
type ProfileList = { current: string; profiles: Profile[] };

export default function ProfilesSettings({ onError }: { onError: (message: string) => void }) {
  const [list, setList] = useState<ProfileList | null>(null);
  const [name, setName] = useState('');
  const [editing, setEditing] = useState<{ id: string; name: string } | null>(null);
  const [dialog, confirm] = useConfirm();
  useEffect(() => { void invoke<ProfileList>('list_profiles').then(setList).catch(e => onError(String(e))); }, [onError]);

  const change = (work: Promise<ProfileList>, done?: () => void) => work.then(next => { setList(next); onError(''); done?.(); }).catch(e => onError(String(e)));
  const create = () => void change(invoke<ProfileList>('create_profile', { name }), () => setName(''));
  const rename = () => { if (editing) void change(invoke<ProfileList>('rename_profile', { id: editing.id, name: editing.name }), () => setEditing(null)); };
  const remove = async (profile: Profile) => {
    if (await confirm(`Delete the profile ${profile.name}? Its services, songs, settings and copied media are removed from this computer and cannot be brought back.`, 'Delete profile')) void change(invoke<ProfileList>('delete_profile', { id: profile.id }));
  };
  const switchTo = async (profile: Profile) => {
    if (await confirm(`PALTO restarts to open the profile ${profile.name}. Its screens, services and songs replace the ones you see now.`, 'Switch and restart')) void invoke('switch_profile', { id: profile.id }).catch(e => onError(String(e)));
  };

  if (!list) return <div className="settings-fields"><p>Loading profiles…</p></div>;
  return <div className="settings-fields profile-settings">
    <fieldset><legend>Profiles</legend>
      <small>Each profile is a separate set of services, songs, media, themes, Bibles and settings, for a room, campus or event. The Main profile is everything you had before.</small>
      <ul className="profile-list" aria-label="Profiles">{list.profiles.map(profile => <li key={profile.id} aria-current={profile.current || undefined}>
        {editing?.id === profile.id
          ? <input aria-label={`New name for ${profile.name}`} autoFocus value={editing.name} maxLength={40} onChange={e => setEditing({ id: profile.id, name: e.target.value })} onKeyDown={e => { if (e.key === 'Enter') rename(); if (e.key === 'Escape') { e.stopPropagation(); setEditing(null); } }}/>
          : <span className="profile-name"><strong>{profile.name}</strong>{profile.current && <small>In use</small>}</span>}
        <span className="profile-actions">
          {editing?.id === profile.id ? <><button onClick={rename}>Save</button><button onClick={() => setEditing(null)}>Cancel</button></> : <>
            {!profile.current && <button onClick={() => void switchTo(profile)}>Switch</button>}
            {!profile.is_default && <button onClick={() => setEditing({ id: profile.id, name: profile.name })}>Rename</button>}
            {!profile.is_default && !profile.current && <button className="danger-action" onClick={() => void remove(profile)}>Delete</button>}
          </>}
        </span>
      </li>)}</ul>
    </fieldset>
    <fieldset><legend>New profile</legend>
      <label>Name<input value={name} maxLength={40} placeholder="Youth room" onChange={e => setName(e.target.value)} onKeyDown={e => { if (e.key === 'Enter' && name.trim()) create(); }}/></label>
      <button disabled={!name.trim()} onClick={create}>Create profile</button>
      <small>A new profile starts empty, with the demo service and the built-in Bibles. To open one straight away, start PALTO with --profile="Youth room".</small>
    </fieldset>
    {dialog}
  </div>;
}
