import { Column } from '../schedule-r5/parts';

export const title = 'Picked: bigger thumbnails';
export const idea = 'Same clicks as v1, with larger thumbnails and a second line per item (parts and slides, or media notes like “On confidence”), so an item is recognisable before you open it.';

export default function Variant() {
  return <Column big/>;
}
