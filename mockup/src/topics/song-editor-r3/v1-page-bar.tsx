import { useState } from 'react';
import { Btn, Col, Muted } from '../../kit';
import { BackgroundPick, Canvas, Filmstrip, Frame, GraphicProps, useSheet } from '../song-editor-r2/shell';
import { PageBar, SimpleParts, WordsPage } from './shell';

export const title = 'Resolve-style page bar';
export const idea = 'Two pages switched from a big page bar along the bottom, like Resolve’s Cut / Edit / Fusion. 1, Words is the text sheet with the simple parts list. 2, Graphics is the screen-first editor: big slide, graphic panel, filmstrip.';

export default function Variant() {
  const s = useSheet();
  const [page, setPage] = useState('Words');
  return <Frame s={s}>
    {page === 'Words' ? <WordsPage s={s}/> : <>
      <div className="wf-row wf-grow" style={{ gap: 12 }}>
        <SimpleParts s={s} marks/>
        <Col grow gap={6}><Canvas s={s} size={30}/></Col>
        <Col w={300} gap={8}><GraphicProps s={s}/><BackgroundPick/><Muted>The lyrics are the base layer here: to change words, go back to page 1.</Muted></Col>
      </div>
      <Filmstrip s={s} h={100}/>
    </>}
    <PageBar pages={['Words', 'Graphics']} page={page} setPage={setPage} right={page === 'Words' ? <Btn onClick={() => setPage('Graphics')}>Next: Graphics ›</Btn> : <Btn onClick={() => setPage('Words')}>‹ Words</Btn>}/>
  </Frame>;
}
