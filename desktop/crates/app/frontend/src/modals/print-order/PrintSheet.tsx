import type { PrintBlock } from '../../service/printOrder';

type Props = { title: string; when: string; leader?: string; blocks: PrintBlock[] };

export default function PrintSheet({ title, when, leader, blocks }: Props) {
  return <article className="print-sheet">
    <header><h1>{title}</h1><p>{when}{leader ? `, led by ${leader}` : ''}</p></header>
    {blocks.map(block => block.section
      ? <h2 key={block.id}>{block.time && <time>{block.time}</time>}{block.title}</h2>
      : <section key={block.id} className="print-item">
        <h3>{block.time && <time>{block.time}</time>}{block.title}<small>{block.kind}</small></h3>
        {block.order && <p className="print-order">Order: {block.order}</p>}
        {block.notes && <p className="print-notes">{block.notes}</p>}
        {block.words.map((word, index) => <div key={index} className="print-words">{word.label && <b>{word.label}</b>}<p>{word.text}</p></div>)}
      </section>)}
  </article>;
}
