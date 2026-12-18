import type { QuizQuestion } from '../../../api/models';
import { Icon } from '../../../ui/Icons';

type Props = { questions: QuizQuestion[]; onChange: (questions: QuizQuestion[]) => void };

export default function QuizQuestions({ questions, onChange }: Props) {
  const edit = (index: number, change: Partial<QuizQuestion>) => onChange(questions.map((q, i) => i === index ? { ...q, ...change } : q));
  const choice = (index: number, at: number, text: string) => edit(index, { choices: questions[index].choices.map((c, i) => i === at ? text : c) });
  const drop = (index: number, at: number) => {
    const { choices, answer } = questions[index];
    edit(index, { choices: choices.filter((_, i) => i !== at), answer: answer === undefined || answer === at ? undefined : answer > at ? answer - 1 : answer });
  };
  return <div className="quiz-list">
    <p className="field-hint">Each question is one slide, then one slide with its answer when you mark a choice as correct. Step through with Next.</p>
    {questions.map((question, index) => <fieldset key={index} className="quiz-question">
      <legend>Question {index + 1}</legend>
      <div className="quiz-row">
        <input aria-label={`Question ${index + 1}`} value={question.prompt} placeholder="Who built the ark?" onChange={e => edit(index, { prompt: e.target.value })}/>
        <button className="icon-button" aria-label={`Remove question ${index + 1}`} onClick={() => onChange(questions.filter((_, i) => i !== index))}><Icon name="trash"/></button>
      </div>
      {question.choices.map((text, at) => <div key={at} className="quiz-row">
        <input type="radio" aria-label={`Choice ${at + 1} is correct`} name={`quiz-${index}`} checked={question.answer === at} onChange={() => edit(index, { answer: at })}/>
        <input aria-label={`Question ${index + 1} choice ${at + 1}`} value={text} placeholder={`Choice ${String.fromCharCode(65 + at)}`} onChange={e => choice(index, at, e.target.value)}/>
        <button className="icon-button" aria-label={`Remove choice ${at + 1}`} onClick={() => drop(index, at)}><Icon name="close"/></button>
      </div>)}
      <div className="quiz-row"><button onClick={() => edit(index, { choices: [...question.choices, ''] })}><Icon name="plus"/>Add a choice</button></div>
    </fieldset>)}
    <button onClick={() => onChange([...questions, { prompt: '', choices: ['', ''] }])}><Icon name="plus"/>Add a question</button>
  </div>;
}
