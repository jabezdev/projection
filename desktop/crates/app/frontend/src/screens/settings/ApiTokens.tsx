import { useState } from 'react';
import { invoke } from '../../api/tauri';
import type { Role } from '../../api/input';
import { RoleSelect } from './RoleSelect';
import { roleHelp } from './roleHelp';

type Props = { port: number; lan: boolean; onChange: () => void; onError: (message: string) => void };

export default function ApiTokens({ port, lan, onChange, onError }: Props) {
  const [name, setName] = useState('');
  const [role, setRole] = useState<Role>('operator');
  const [token, setToken] = useState('');
  const create = () => void invoke<string>('create_api_token', { name: name.trim() || 'API token', role })
    .then(created => { setToken(created); setName(''); onChange(); })
    .catch(e => onError(String(e)));
  return <fieldset><legend>Scripts, Companion and AI assistants</legend>
    <small>Programs on this computer can use the API at <code>http://127.0.0.1:{port}/api/v1/</code> without a token. {lan ? 'Programs on other computers need a token:' : 'To use it from another computer, turn on network access above, then make a token:'}</small>
    <label>Name<input aria-label="Token name" placeholder="Companion" value={name} onChange={e => setName(e.target.value)}/></label>
    <label>It can<RoleSelect value={role} onChange={setRole} label="Role of the new token"/></label>
    <small>{roleHelp[role]}</small>
    <button onClick={create}>Make a token</button>
    {token && <><small>Copy this now. It is shown once and cannot be looked up later. Remove it from the devices list to stop it working.</small><code className="remote-url" aria-label="New token">{token}</code></>}
    <small>From a terminal: <code>PALTO.exe state</code>, <code>PALTO.exe black on</code>, <code>PALTO.exe mcp</code> (for AI assistants, which can only look unless you add <code>--allow navigate</code> or <code>--allow operate</code>).</small>
  </fieldset>;
}
