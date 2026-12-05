import { Col } from '../../kit';
import { ScheduleList } from '../../blocks';
import { useOperator } from '../../data/operator';
import { Column } from './shell';

export const title = 'Current schedule';
export const idea = 'Today’s list: sections, one row per item, part keys under songs; edits hide in each row’s ⋯ menu or a right-click on a part key.';

export default function Variant() {
  const op = useOperator();
  return <Column><Col grow scroll><ScheduleList op={op}/></Col></Column>;
}
