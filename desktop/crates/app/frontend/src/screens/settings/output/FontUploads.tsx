import { useState } from 'react';
import { invoke, isTauri } from '../../../api/tauri';
import { refreshFonts, useFonts } from '../../../output/useFonts';

export default function FontUploads() {
  const { uploaded } = useFonts();
  const [error, setError] = useState('');
  const add = async () => {
    setError('');
    try { await invoke('upload_font'); await refreshFonts(); } catch (e) { setError(String(e)); }
  };
  const remove = async (file: string) => {
    setError('');
    try { await invoke('remove_font', { file }); await refreshFonts(); } catch (e) { setError(String(e)); }
  };
  if (!isTauri()) return null;
  return <fieldset className="font-uploads"><legend>Fonts</legend>
    <small>Add a .ttf or .otf file and it shows up in every font box, on this computer. Only add fonts you are licensed to use.</small>
    {error && <p role="alert" className="ui-error">{error}</p>}
    {uploaded.map(font => <div className="font-upload-row" key={font.file}><span>{font.families.join(', ') || font.file}<small>{font.file}</small></span><button type="button" onClick={() => void remove(font.file)}>Remove</button></div>)}
    <button type="button" onClick={() => void add()}>Add font file</button>
  </fieldset>;
}
