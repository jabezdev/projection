import { useState } from 'react';
import { roomCommand, type PollView } from '../../api/room';

type Props = { poll: PollView | null; onError: (message: string) => void };

export default function PollPanel({ poll, onError }: Props) {
  const [question, setQuestion] = useState('');
  const [answers, setAnswers] = useState('Yes\nNo');
  const run = (command: string, args?: Record<string, unknown>) => roomCommand(command, args).catch(e => onError(String(e)));
  if (!poll) return <form className="room-panel" onSubmit={event => { event.preventDefault(); void run('room_poll_start', { question, options: answers.split('\n') }).then(() => setQuestion('')); }}>
    <h3>Poll</h3>
    <input aria-label="Poll question" maxLength={140} placeholder="Ask the congregation a question" value={question} onChange={e => setQuestion(e.target.value)}/>
    <textarea aria-label="Poll answers, one per line" rows={3} value={answers} onChange={e => setAnswers(e.target.value)}/>
    <small>One answer per line, from 2 to 6. Phones on the congregation link vote with one tap.</small>
    <button className="primary-action" disabled={!question.trim()}>Start the poll</button>
  </form>;
  const top = Math.max(1, ...(poll.counts ?? [0]));
  return <div className="room-panel">
    <h3>Poll: {poll.question}</h3>
    <ul className="room-results">{poll.options.map((option, index) => <li key={option}>
      <span className="room-bar" style={{ width: `${((poll.counts?.[index] ?? 0) / top) * 100}%` }}/>
      <span>{option}</span><b>{poll.counts?.[index] ?? 0}</b>
    </li>)}</ul>
    <small>{poll.total} vote{poll.total === 1 ? '' : 's'}. {poll.open ? 'Voting is open.' : 'Voting is closed.'}</small>
    <div className="room-row">
      <button className="primary-action" onClick={() => void run('room_poll_show')}>Show results on screen</button>
      {poll.open && <button onClick={() => void run('room_poll_close')}>Close voting</button>}
      <button onClick={() => void run('room_poll_end')}>End the poll</button>
    </div>
  </div>;
}
