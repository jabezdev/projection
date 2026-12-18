export type IcsEvent = { uid: string; startMs: number; title: string; minutes?: number; description?: string };

const DEFAULT_MINUTES = 90;
const LINE = 74;

const stamp = (ms: number) => new Date(ms).toISOString().replace(/[-:]/g, "").replace(/\.\d{3}/, "");
const escape = (text: string) => text.replace(/\\/g, "\\\\").replace(/;/g, "\;").replace(/,/g, "\\,").replace(/\r?\n/g, "\\n");

function fold(line: string): string {
  const bytes = new TextEncoder().encode(line);
  if (bytes.length <= LINE) return line;
  const parts: string[] = [];
  let current = "";
  let size = 0;
  for (const char of line) {
    const width = new TextEncoder().encode(char).length;
    if (size + width > (parts.length ? LINE - 1 : LINE)) { parts.push(current); current = ""; size = 0; }
    current += char;
    size += width;
  }
  parts.push(current);
  return parts.join("\r\n ");
}

export function icsCalendar(events: IcsEvent[], now: number, name = "PALTO services"): string {
  const lines = ["BEGIN:VCALENDAR", "VERSION:2.0", "PRODID:-//PALTO//Services//EN", "CALSCALE:GREGORIAN", `X-WR-CALNAME:${escape(name)}`];
  for (const event of events) {
    lines.push(
      "BEGIN:VEVENT",
      `UID:${event.uid}@palto`,
      `DTSTAMP:${stamp(now)}`,
      `DTSTART:${stamp(event.startMs)}`,
      `DTEND:${stamp(event.startMs + (event.minutes ?? DEFAULT_MINUTES) * 60_000)}`,
      `SUMMARY:${escape(event.title)}`,
      ...(event.description ? [`DESCRIPTION:${escape(event.description)}`] : []),
      "END:VEVENT",
    );
  }
  lines.push("END:VCALENDAR");
  return lines.map(fold).join("\r\n") + "\r\n";
}
