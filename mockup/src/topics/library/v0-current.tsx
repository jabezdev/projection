import { Box, Btn, Col, Grid, H, Muted, Row, Screen } from '../../kit';
import { entryId } from '../../data/library';
import { Details, FilterChips, ImportButtons, MissingBanner, Search, Tile, useLibrary } from './shell';

export const title = 'Current dialog';
export const idea = 'Today: a modal over the operator screen. Search and import buttons on top, type chips, a missing-files banner, a tile grid, and a details panel when a tile is selected.';

export default function Variant() {
  const lib = useLibrary();
  return <Screen>
    <Box grow style={{ margin: 24 }}>
      <Row center gap={6}>
        <H>Library</H><Search lib={lib}/><ImportButtons/><Btn>✕</Btn>
      </Row>
      <FilterChips lib={lib}/>
      <MissingBanner/>
      <Row grow gap={10}>
        <Col grow scroll>
          <Grid cols={5} gap={12}>{lib.list.map(e => <Tile key={entryId(e)} lib={lib} entry={e}/>)}</Grid>
          {!lib.list.length && <Muted>Nothing matches. Song lyrics are searched too.</Muted>}
        </Col>
        {lib.current && <Details entry={lib.current}/>}
      </Row>
      <Muted>Double-click a song to open the song editor.</Muted>
    </Box>
  </Screen>;
}
