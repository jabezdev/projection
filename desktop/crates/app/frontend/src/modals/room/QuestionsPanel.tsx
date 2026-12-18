import { roomCommand, type Question, type QuestionStatus } from '../../api/room';

type Props = { open: boolean; questions: Question[]; onError: (message: string) => void };

const labels: Record<QuestionStatus, string> = { pending: 'Waiting', approved: 'Approved', hidden: 'Hidden', answered: 'Answered' };

export default function QuestionsPanel({ open, questions, onError }: Props) {
  const run = (command: string, args?: Record<string, unknown>) => roomCommand(command, args).catch(e => onError(String(e)));
  const copy = async () => {
    try { await navigator.clipboard.writeText(String(await roomCommand('room_questions_export') ?? '')); } catch (e) { onError(`Cannot copy the questions: ${String(e)}`); }
  };
  return <div className="room-panel">
    <h3>Questions from the congregation</h3>
    <label className="setting-check"><input type="checkbox" checked={open} onChange={e => void run('room_qa_open', { open: e.target.checked })}/>Phones can send questions</label>
    {!questions.length && <small>{open ? 'No questions yet.' : 'Turn this on to let phones on the congregation link ask questions. You approve each one before others see it.'}</small>}
    <ul className="room-questions">{questions.map(question => <li key={question.id} data-status={question.status}>
      <span><strong>{question.text}</strong><small>{question.name || 'No name'}, {labels[question.status]}, {question.votes} vote{question.votes === 1 ? '' : 's'}</small></span>
      <button className="primary-action" onClick={() => void run('room_question_show', { id: question.id })}>Show</button>
      {question.status !== 'approved' && <button onClick={() => void run('room_question_set', { id: question.id, status: 'approved' })}>Approve</button>}
      {question.status !== 'hidden' && <button onClick={() => void run('room_question_set', { id: question.id, status: 'hidden' })}>Hide</button>}
      <button aria-label={`Remove question: ${question.text}`} onClick={() => void run('room_question_remove', { id: question.id })}>Remove</button>
    </li>)}</ul>
    {questions.length > 0 && <div className="room-row"><button onClick={() => void copy()}>Copy the list</button><button onClick={() => void run('room_questions_clear')}>Clear all questions</button></div>}
  </div>;
}
