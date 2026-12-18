import { expect, test } from "bun:test";
import { icsCalendar } from "./ics";

const NOW = Date.UTC(2026, 11, 1, 8, 30);

test("each service becomes an event in UTC with an end after the usual length", () => {
  const text = icsCalendar([{ uid: "abc", startMs: Date.UTC(2026, 11, 20, 10, 0), title: "Sunday Service" }], NOW);
  expect(text.startsWith("BEGIN:VCALENDAR\r\n")).toBe(true);
  expect(text).toContain("UID:abc@palto\r\n");
  expect(text).toContain("DTSTAMP:20261201T083000Z\r\n");
  expect(text).toContain("DTSTART:20261220T100000Z\r\n");
  expect(text).toContain("DTEND:20261220T113000Z\r\n");
  expect(text.endsWith("END:VCALENDAR\r\n")).toBe(true);
});

test("commas, semicolons and line breaks in names are escaped", () => {
  const text = icsCalendar([{ uid: "x", startMs: NOW, title: "Praise, Worship; More", description: "Line one\nLine two" }], NOW);
  expect(text).toContain("SUMMARY:Praise\\, Worship\; More\r\n");
  expect(text).toContain("DESCRIPTION:Line one\\nLine two\r\n");
});

test("long lines are folded at 75 bytes without splitting a character", () => {
  const text = icsCalendar([{ uid: "x", startMs: NOW, title: "é".repeat(80) }], NOW);
  for (const line of text.split("\r\n")) expect(new TextEncoder().encode(line).length).toBeLessThanOrEqual(75);
  expect(text.replace(/\r\n /g, "")).toContain(`SUMMARY:${"é".repeat(80)}`);
});
