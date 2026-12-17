import { useRef, useState } from 'react';
import type { StageState } from '../../../api/useEngine';
import { stageCommand } from './stageCommand';

export function useStageNote(stage: StageState | undefined, onError: (message: string) => void) {
  const live = stage?.message ?? '';
  const [message, setMessage] = useState(live);
  const [seen, setSeen] = useState(live);
  const [editing, setEditing] = useState(false);
  const [intent, setIntent] = useState<boolean | null>(null);
  const shown = intent ?? !!live;
  const queued = useRef<string | null>(null);
  const sending = useRef(false);
  if (live !== seen) {
    setSeen(live);
    setIntent(null);
    if (live && !editing) setMessage(live);
  }
  const send = async (text: string) => {
    queued.current = text.trim();
    if (sending.current) return;
    sending.current = true;
    try {
      while (queued.current !== null) {
        const next = queued.current;
        queued.current = null;
        await stageCommand({ type: 'set_stage_message', payload: { text: next } });
      }
    } catch (e) { queued.current = null; setIntent(null); onError(String(e)); }
    finally { sending.current = false; }
  };
  const publish = (text: string) => {
    setIntent(!!text.trim());
    void send(text);
  };
  const edit = (text: string) => {
    setMessage(text);
    if (shown) publish(text);
  };
  const say = (text: string) => {
    setMessage(text);
    publish(text);
  };
  const toggle = () => {
    if (shown) publish('');
    else if (message.trim()) publish(message);
  };
  const clear = () => {
    setMessage('');
    if (shown) publish('');
  };
  return { message, shown, setEditing, edit, toggle, clear, say };
}
