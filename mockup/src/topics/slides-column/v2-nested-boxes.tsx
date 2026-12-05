import { Box, Col, Hr, Tag } from '../../kit';
import { Body, Headline, Shell, sections, useStream } from './parts';

export const title = 'Boxes like the left';
export const idea = 'The same nested boxes as the schedule column: a section is a box with its name in the frame, items are ruled rows with the same thumbnail and summary, and an item’s lines hang under its title, indented past the thumbnail.';

export default function Variant() {
  const s = useStream();
  return <Shell s={s}>
    <Col gap={14} style={{ padding: 10 }}>
      {sections.map(section => <Box key={section.id} gap={6} style={{ padding: 8 }}
        title={<>{section.title} <Tag round>{section.items.length}</Tag>{s.liveSection?.id === section.id && <> <Tag round>● live</Tag></>}</>}>
        {section.items.map((item, i) => <Col key={item.id} gap={6}>
          {i > 0 && <Hr/>}
          <Headline item={item} w={64} live={s.op.isOnAir(item.id)}/>
          <div style={{ paddingLeft: 72 }}><Body op={s.op} item={item} grid={s.grid}/></div>
        </Col>)}
      </Box>)}
    </Col>
  </Shell>;
}
