import { Box, Col, Grid, Muted } from '../../kit';
import { ItemMenu } from '../../blocks';
import { items, service } from '../../data/service';
import { useOperator } from '../../data/operator';
import { ItemHead, PartKeys, Workspace, hasParts } from './shell';

export const title = 'Section spine';
export const idea = 'A table: the section cell spans every row it owns, like a merged spreadsheet cell, so its start and end are one tall block; each item cell holds its row and part keys.';

export default function Variant() {
  const op = useOperator();
  return <Workspace op={op} list={inspect => <Grid cols="92px 1fr" gap={0}>
    {service.sections.flatMap(section => [
      <Box key={section.id} gap={4} style={{ gridRow: `span ${section.items.length}`, padding: 6 }}>
        <b>{section.title}</b><Muted>{section.items.length} item{section.items.length > 1 ? 's' : ''}</Muted><ItemMenu/>
      </Box>,
      ...section.items.map(item => <Box key={item.id} gap={3} style={{ padding: 4 }}>
        <ItemHead op={op} item={item} inspect={inspect} bare prefix={<Muted>{items.indexOf(item) + 1}</Muted>}/>
        {hasParts(item) && <Col style={{ paddingLeft: 12 }}><PartKeys op={op} item={item}/></Col>}
      </Box>),
    ])}
  </Grid>}/>;
}
