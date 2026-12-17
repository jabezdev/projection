import type { useStageNote } from './useStageNote';
import { QUICK_MESSAGES } from './quickMessages';

export default function StageNote({ note }: { note: ReturnType<typeof useStageNote> }) {
  const { message, shown, setEditing, edit, toggle, clear, say } = note;
  return <div className={`stage-note-card${shown ? ' is-live' : ''}`}>
    <textarea aria-label="Message for the stage" placeholder="Note to the stage…" rows={3} autoComplete="off" value={message}
      onFocus={() => setEditing(true)} onBlur={() => setEditing(false)} onChange={e => edit(e.target.value)}
      onKeyDown={e => { if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) { e.preventDefault(); toggle(); } }}/>
    <div className="stage-quick" role="group" aria-label="Quick messages">
      {QUICK_MESSAGES.map(text => <button key={text} type="button" className={shown && message === text ? 'is-live' : ''} aria-pressed={shown && message === text} onClick={() => say(shown && message === text ? '' : text)}>{text}</button>)}
    </div>
    <div className="stage-note-actions">
      <button className="stage-note-clear" type="button" disabled={!message} title="Clear the note" onClick={clear}>Clear</button>
      <button className={`stage-note-send${shown ? ' is-live' : ''}`} type="button" disabled={!shown && !message.trim()} title={`${shown ? 'Hide from' : 'Show on'} the stage (Ctrl+Enter)`} onClick={toggle}>{shown ? 'Hide from stage' : 'Show on stage'}</button>
    </div>
    <span className="sr-only" role="status">{shown ? 'Note on stage' : ''}</span>
  </div>;
}
