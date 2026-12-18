import { test } from 'node:test';
import assert from 'node:assert/strict';
import { adventStart, describeDay, easter, liturgicalDay } from './liturgy.ts';

const ymd = date => `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, '0')}-${String(date.getDate()).padStart(2, '0')}`;
const day = (y, m, d) => liturgicalDay(new Date(y, m - 1, d));

test('Easter follows the Western computus', () => {
  assert.deepEqual([2024, 2025, 2026, 2027, 2038].map(y => ymd(easter(y))), ['2024-03-31', '2025-04-20', '2026-04-05', '2027-03-28', '2038-04-25']);
});

test('Advent begins on the fourth Sunday before Christmas', () => {
  assert.equal(ymd(adventStart(2025)), '2025-11-30');
  assert.equal(ymd(adventStart(2026)), '2026-11-29');
  assert.equal(ymd(adventStart(2022)), '2022-11-27');
});

test('Advent Sundays name the season and the year of the cycle', () => {
  assert.deepEqual(day(2026, 12, 13), { name: 'Third Sunday of Advent', season: 'Advent', color: 'purple', year: 'B', cycle: 'I' });
  assert.equal(day(2026, 12, 20).name, 'Fourth Sunday of Advent');
  assert.equal(day(2025, 11, 30).year, 'A');
  assert.equal(day(2025, 11, 30).cycle, 'II');
  assert.equal(day(2026, 11, 22).year, 'A');
});

test('Christmas and Epiphany', () => {
  assert.equal(day(2026, 12, 25).name, 'Christmas Day');
  assert.equal(day(2026, 12, 27).name, 'First Sunday after Christmas');
  assert.equal(day(2027, 1, 3).name, 'Second Sunday after Christmas');
  assert.equal(day(2027, 1, 6).name, 'Epiphany of the Lord');
  assert.equal(day(2027, 1, 10).name, 'Baptism of the Lord');
  assert.equal(day(2027, 1, 17).name, 'Second Sunday after the Epiphany');
  assert.equal(day(2027, 2, 7).name, 'Transfiguration Sunday');
});

test('Lent, Holy Week and Easter 2026', () => {
  assert.equal(day(2026, 2, 18).name, 'Ash Wednesday');
  assert.equal(day(2026, 2, 22).name, 'First Sunday of Lent');
  assert.equal(day(2026, 3, 22).name, 'Fifth Sunday of Lent');
  assert.deepEqual([day(2026, 3, 29).name, day(2026, 3, 29).color], ['Palm Sunday', 'red']);
  assert.equal(day(2026, 4, 2).name, 'Maundy Thursday');
  assert.equal(day(2026, 4, 3).name, 'Good Friday');
  assert.equal(day(2026, 4, 5).name, 'Easter Sunday');
  assert.equal(day(2026, 4, 12).name, 'Second Sunday of Easter');
  assert.equal(day(2026, 5, 14).name, 'Ascension Day');
  assert.equal(day(2026, 5, 17).name, 'Seventh Sunday of Easter');
});

test('Pentecost and the long green season', () => {
  assert.equal(day(2026, 5, 24).name, 'Day of Pentecost');
  assert.equal(day(2026, 5, 31).name, 'Trinity Sunday');
  assert.deepEqual([day(2026, 6, 7).name, day(2026, 6, 7).color], ['Second Sunday after Pentecost', 'green']);
  assert.equal(day(2026, 11, 22).name, 'Christ the King');
  assert.equal(day(2026, 6, 9).name, null);
});

test('a day is described for the service details', () => {
  assert.equal(describeDay(day(2026, 12, 13)), 'Third Sunday of Advent, Year B (purple)');
  assert.equal(describeDay(day(2026, 6, 9)), 'Ordinary Time, Year A (green)');
});
