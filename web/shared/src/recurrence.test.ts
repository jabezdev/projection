import { expect, test } from "bun:test";
import { repeatKey, withRepeat } from "./recurrence";
import { sundayTemplate } from "./templates";

test("the stored repeat picks its menu entry", () => {
  expect(repeatKey(undefined)).toBe("none");
  expect(repeatKey({ everyWeeks: 3 })).toBe("week-3");
  expect(repeatKey({ monthlyNth: 5 })).toBe("month-last");
});

test("every other week remembers which Sunday it counts from, and none clears the rule", () => {
  const every2 = withRepeat(sundayTemplate(), { everyWeeks: 2 });
  expect(every2.repeat?.fromMs).toBeGreaterThan(Date.now() - 1000);
  expect(new Date(every2.repeat!.fromMs!).getDay()).toBe(0);
  expect(withRepeat(every2, { monthlyNth: 1 }).repeat).toEqual({ monthlyNth: 1 });
  expect("repeat" in withRepeat(every2, undefined)).toBe(false);
});
