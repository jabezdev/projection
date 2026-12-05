import type { useStageNote } from './useStageNote';

export default function StageNote({ note }: { note: ReturnType<typeof useStageNote> }) {
  const { message, shown, setEditing, edit, toggle, clear } = note;
  return <div className={`stage-note-card${shown ? ' is-live' : ''}`}>
    <textarea aria-label="Message for the stage" placeholder="Note to the stage…" rows={3} autoComplete="off" value={message}
      onFocus={() => setEditing(true)} onBlur={() => setEditing(false)} onChange={e => edit(e.target.value)}
      onKeyDown={e => { if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) { e.preventDefault(); toggle(); } }}/>
    <div className="stage-note-actions">
      <button className="stage-note-clear" type="button" disabled={!message} title="Clear the note" onClick={clear}>Clear</button>
      <button className={`stage-note-send${shown ? ' is-live' : ''}`} type="button" disabled={!shown && !message.trim()} title={`${shown ? 'Hide from' : 'Show on'} the stage (Ctrl+Enter)`} onClick={toggle}>{shown ? 'Hide from stage' : 'Show on stage'}</button>
    </div>
    <span className="sr-only" role="status">{shown ? 'Note on stage' : ''}</span>
  </div>;
}
