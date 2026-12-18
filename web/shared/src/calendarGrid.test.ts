import { expect, test } from "bun:test";
import { dayKey, monthGrid } from "./calendarGrid";

test("December 2026 starts on a Tuesday and fills five weeks", () => {
  const weeks = monthGrid(2026, 11);
  expect(weeks).toHaveLength(5);
  expect(weeks[0].map((d) => d.date.getDate())).toEqual([29, 30, 1, 2, 3, 4, 5]);
  expect(weeks[0].map((d) => d.inMonth)).toEqual([false, false, true, true, true, true, true]);
  expect(weeks[4][6].date.getDate()).toBe(2);
});

test("a Monday start shifts the first row, and February 2027 fits four weeks from Monday", () => {
  expect(monthGrid(2026, 11, 1)[0][0].date.getDate()).toBe(30);
  expect(monthGrid(2027, 1, 1)).toHaveLength(4);
});

test("a day key ignores the time", () => {
  expect(dayKey(new Date(2026, 11, 20, 9))).toBe(dayKey(new Date(2026, 11, 20, 23)));
});
