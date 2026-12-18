import CommitInput from './CommitInput';
import type { OutputDef, TextFormat } from '../../../output/outputs';

type Props = { output: OutputDef; onChange: (changes: Partial<OutputDef>) => void };

export default function TextFileSettings({ output, onChange }: Props) {
  const file = output.textFile;
  return <fieldset>
    <legend>Text file</legend>
    <label className="check">
      <input type="checkbox" checked={Boolean(file)} onChange={e => onChange({ textFile: e.target.checked ? { path: file?.path || '', format: 'text' } : undefined })}/>
      Write the words on screen to a file (for OBS text sources, vMix titles, subtitles)
    </label>
    {file && <>
      <label>File
        <CommitInput key={`${output.id}:${file.path}`} value={file.path} placeholder="C:\Users\Church\Documents\now.txt" onCommit={path => onChange({ textFile: { ...file, path } })}/>
      </label>
      <label>Format
        <select value={file.format} onChange={e => onChange({ textFile: { ...file, format: e.target.value as TextFormat } })}>
          <option value="text">Plain text</option>
          <option value="subtitles">Subtitle file (.srt)</option>
        </select>
      </label>
      {!file.path && <small>Type where the file should go. It is rewritten on every slide change.</small>}
    </>}
  </fieldset>;
}
