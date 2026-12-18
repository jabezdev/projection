export type LiturgicalColor = 'purple' | 'white' | 'green' | 'red';
export type LiturgicalDay = { name: string | null; season: string; color: LiturgicalColor; year: 'A' | 'B' | 'C'; cycle: 'I' | 'II' };

const DAY = 1;
const ORDINALS = ['First', 'Second', 'Third', 'Fourth', 'Fifth', 'Sixth', 'Seventh', 'Eighth', 'Ninth', 'Tenth', 'Eleventh', 'Twelfth', 'Thirteenth', 'Fourteenth', 'Fifteenth', 'Sixteenth', 'Seventeenth', 'Eighteenth', 'Nineteenth', 'Twentieth', 'Twenty-first', 'Twenty-second', 'Twenty-third', 'Twenty-fourth', 'Twenty-fifth', 'Twenty-sixth', 'Twenty-seventh', 'Twenty-eighth', 'Twenty-ninth'];

const at = (year: number, month: number, day: number) => new Date(year, month, day);
const shift = (date: Date, days: number) => at(date.getFullYear(), date.getMonth(), date.getDate() + days * DAY);
const days = (a: Date, b: Date) => Math.round((Date.UTC(a.getFullYear(), a.getMonth(), a.getDate()) - Date.UTC(b.getFullYear(), b.getMonth(), b.getDate())) / 86_400_000);

export function easter(year: number): Date {
  const a = year % 19, b = Math.floor(year / 100), c = year % 100, d = Math.floor(b / 4), e = b % 4, f = Math.floor((b + 8) / 25);
  const g = Math.floor((b - f + 1) / 3), h = (19 * a + b - d - g + 15) % 30, i = Math.floor(c / 4), k = c % 4;
  const l = (32 + 2 * e + 2 * i - h - k) % 7, m = Math.floor((a + 11 * h + 22 * l) / 451);
  const month = Math.floor((h + l - 7 * m + 114) / 31), day = ((h + l - 7 * m + 114) % 31) + 1;
  return at(year, month - 1, day);
}

export function adventStart(year: number): Date {
  const christmas = at(year, 11, 25);
  return shift(christmas, -(christmas.getDay() || 7) - 21);
}

const nth = (n: number) => ORDINALS[n - 1] ?? `${n}th`;

function lent(date: Date, pascha: Date): Pick<LiturgicalDay, 'name' | 'season' | 'color'> | null {
  const offset = days(date, pascha);
  if (offset < -46 || offset > 0) return null;
  if (offset === -46) return { name: 'Ash Wednesday', season: 'Lent', color: 'purple' };
  if (offset === -7) return { name: 'Palm Sunday', season: 'Holy Week', color: 'red' };
  if (offset === -3) return { name: 'Maundy Thursday', season: 'Holy Week', color: 'white' };
  if (offset === -2) return { name: 'Good Friday', season: 'Holy Week', color: 'red' };
  if (offset === -1) return { name: 'Holy Saturday', season: 'Holy Week', color: 'purple' };
  if (offset === 0) return { name: 'Easter Sunday', season: 'Easter', color: 'white' };
  const sunday = date.getDay() === 0;
  return { name: sunday ? `${nth((offset + 42) / 7 + 1)} Sunday of Lent` : null, season: offset > -7 ? 'Holy Week' : 'Lent', color: offset > -7 ? 'red' : 'purple' };
}

function afterEpiphany(date: Date, pascha: Date) {
  const ashWednesday = shift(pascha, -46);
  const jan6 = at(date.getFullYear(), 0, 6);
  const sunday = date.getDay() === 0;
  if (date.getMonth() === 0 && date.getDate() === 6) return { name: 'Epiphany of the Lord', season: 'Epiphany', color: 'white' as const };
  if (!sunday) return { name: null, season: 'Epiphany', color: 'green' as const };
  const baptism = shift(jan6, 7 - jan6.getDay());
  const last = shift(ashWednesday, -(ashWednesday.getDay() || 7));
  if (days(date, last) === 0) return { name: 'Transfiguration Sunday', season: 'Epiphany', color: 'white' as const };
  if (days(date, baptism) === 0) return { name: 'Baptism of the Lord', season: 'Epiphany', color: 'white' as const };
  return { name: `${nth(Math.round(days(date, baptism) / 7) + 1)} Sunday after the Epiphany`, season: 'Epiphany', color: 'green' as const };
}

function season(date: Date): Pick<LiturgicalDay, 'name' | 'season' | 'color'> {
  const year = date.getFullYear();
  const pascha = easter(year);
  const offset = days(date, pascha);
  const sunday = date.getDay() === 0;
  const advent = adventStart(year);
  if (days(date, advent) >= 0) {
    if (date.getMonth() === 11 && date.getDate() === 24 && !sunday) return { name: 'Christmas Eve', season: 'Advent', color: 'purple' };
    if (date.getMonth() === 11 && date.getDate() === 25) return { name: 'Christmas Day', season: 'Christmas', color: 'white' };
    if (date.getMonth() === 11 && date.getDate() > 25) return { name: sunday ? `${days(date, at(year, 11, 25)) <= 7 ? 'First' : 'Second'} Sunday after Christmas` : null, season: 'Christmas', color: 'white' };
    return { name: sunday ? `${nth(days(date, advent) / 7 + 1)} Sunday of Advent` : null, season: 'Advent', color: 'purple' };
  }
  if (date.getMonth() === 0 && date.getDate() < 6) return { name: sunday ? `${days(date, at(year - 1, 11, 25)) <= 7 ? 'First' : 'Second'} Sunday after Christmas` : null, season: 'Christmas', color: 'white' };
  if (offset < -46) return afterEpiphany(date, pascha);
  const holy = lent(date, pascha);
  if (holy) return holy;
  if (offset < 49) return offset === 39 ? { name: 'Ascension Day', season: 'Easter', color: 'white' } : { name: sunday ? `${nth(offset / 7 + 1)} Sunday of Easter` : null, season: 'Easter', color: 'white' };
  if (offset === 49) return { name: 'Day of Pentecost', season: 'Pentecost', color: 'red' };
  if (offset === 56) return { name: 'Trinity Sunday', season: 'Ordinary Time', color: 'white' };
  const king = shift(advent, -7);
  if (days(date, king) === 0) return { name: 'Christ the King', season: 'Ordinary Time', color: 'white' };
  return { name: sunday ? `${nth((offset - 49) / 7)} Sunday after Pentecost` : null, season: 'Ordinary Time', color: 'green' };
}

export function liturgicalDay(date: Date): LiturgicalDay {
  const day = at(date.getFullYear(), date.getMonth(), date.getDate());
  const start = days(day, adventStart(day.getFullYear())) >= 0 ? day.getFullYear() : day.getFullYear() - 1;
  return { ...season(day), year: (['A', 'B', 'C'] as const)[start % 3], cycle: (start + 1) % 2 === 1 ? 'I' : 'II' };
}

export const describeDay = (day: LiturgicalDay) => `${day.name ?? day.season}, Year ${day.year} (${day.color})`;
