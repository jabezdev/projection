import { useEffect, useRef, useState } from 'react';
import { roomCommand, type RoomView } from '../../api/room';
import { chimeOn, setChime } from './chime';

const quick = ['OK', 'Got it', 'On it', 'One moment', 'Thank you'];
const time = (ms: number) => new Date(ms).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });

type Props = { room: RoomView; onError: (message: string) => void };

export default function ChatTab({ room, onError }: Props) {
  const [to, setTo] = useState('');
  const [text, setText] = useState('');
  const [sound, setSound] = useState(chimeOn());
  const list = useRef<HTMLOListElement>(null);
  useEffect(() => { if (room.summary.unread > 0) void roomCommand('room_chat_read'); }, [room.summary.unread]);
  useEffect(() => { list.current?.scrollTo({ top: list.current.scrollHeight }); }, [room.chat.length]);
  const send = (message: string) => {
    const body = message.trim();
    if (!body) return;
    roomCommand('room_chat_send', { to: to || null, text: body }).then(() => setText('')).catch(e => onError(String(e)));
  };
  return <div className="room-chat">
    <ol ref={list} className="room-messages" aria-label="Messages">
      {room.chat.map(message => <li key={message.id} data-from={message.from_operator ? 'operator' : 'phone'}>
        <p>{message.text}</p>
        <small>{message.from_operator ? `You to ${message.device ? (room.phones.find(p => p.id === message.device)?.name ?? 'one phone') : 'all phones'}, ${time(message.at_ms)}${message.seen ? ', seen' : ''}` : `${message.name}, ${time(message.at_ms)}`}</small>
      </li>)}
      {!room.chat.length && <li className="room-empty">No messages yet. Phones paired under Settings, Remote can write to you here, and you can answer them.</li>}
    </ol>
    <div className="room-quick" role="group" aria-label="Quick replies">{quick.map(phrase => <button key={phrase} onClick={() => send(phrase)}>{phrase}</button>)}</div>
    <form className="room-compose" onSubmit={event => { event.preventDefault(); send(text); }}>
      <select aria-label="Send to" value={to} onChange={e => setTo(e.target.value)}>
        <option value="">All phones</option>
        {room.phones.map(phone => <option key={phone.id} value={phone.id}>{phone.name}</option>)}
      </select>
      <input aria-label="Message" maxLength={300} placeholder="Write to the phones" value={text} onChange={e => setText(e.target.value)}/>
      <button className="primary-action" disabled={!text.trim()}>Send</button>
    </form>
    <label className="room-sound"><input type="checkbox" checked={sound} onChange={e => { setSound(e.target.checked); setChime(e.target.checked); }}/>Play a sound when a phone writes</label>
  </div>;
}
