import { Icon } from '../../../ui/Icons';
import type { useStageNote } from './useStageNote';

export default function StageNote({ note }: { note: ReturnType<typeof useStageNote> }) {
  const { message, shown, setEditing, edit, toggle, clear } = note;
  return <div className={`stage-note-card${shown ? ' is-live' : ''}`}>
    <form className="stage-note-compose" onSubmit={e => { e.preventDefault(); toggle(); }}>
      <input aria-label="Message for the stage" placeholder="Note to the stage…" autoComplete="off" value={message} onFocus={() => setEditing(true)} onBlur={() => setEditing(false)} onChange={e => edit(e.target.value)}/>
      <button className="stage-note-clear" type="button" disabled={!message} aria-label="Clear note" title="Clear note" onClick={clear}><Icon name="close"/></button>
      <button className={`stage-note-send${shown ? ' is-live' : ''}`} type="submit" disabled={!shown && !message.trim()} title={shown ? 'Hide from the stage (Enter)' : 'Show on the stage (Enter)'}>{shown ? 'Hide' : 'Show'}</button>
    </form>
    <span className="sr-only" role="status">{shown ? 'Note on stage' : ''}</span>
  </div>;
}
