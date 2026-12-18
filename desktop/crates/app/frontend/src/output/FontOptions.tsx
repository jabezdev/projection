import { fontChoices, useFonts } from './useFonts';

export default function FontOptions({ id }: { id: string }) {
  const choices = fontChoices(useFonts());
  return <datalist id={id}>{choices.map(font => <option key={font}>{font}</option>)}</datalist>;
}
