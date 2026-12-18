import { dayKey, monthGrid } from "@magi/shared";
import { ChevronLeft, ChevronRight } from "lucide-react";
import { useState } from "react";
import { Link } from "react-router";

type Entry = { id: string; scheduledAtMs: number; title: string; live?: boolean };

const WEEKDAYS = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const clock = (ms: number) => new Date(ms).toLocaleTimeString(undefined, { hour: "numeric", minute: "2-digit" });

export function ServiceCalendar({ services }: { services: Entry[] }) {
  const [shown, setShown] = useState(() => { const now = new Date(); return { year: now.getFullYear(), month: now.getMonth() }; });
  const step = (by: number) => setShown(({ year, month }) => { const next = new Date(year, month + by, 1); return { year: next.getFullYear(), month: next.getMonth() }; });
  const byDay = new Map<string, Entry[]>();
  for (const service of services) {
    const key = dayKey(new Date(service.scheduledAtMs));
    byDay.set(key, [...(byDay.get(key) ?? []), service].sort((a, b) => a.scheduledAtMs - b.scheduledAtMs));
  }
  const today = dayKey(new Date());
  const title = new Date(shown.year, shown.month, 1).toLocaleDateString(undefined, { month: "long", year: "numeric" });

  return (
    <section className="space-y-2" aria-label="Calendar">
      <div className="flex items-center gap-2">
        <h2 className="text-lg font-semibold">{title}</h2>
        <button className="btn-icon ml-auto" aria-label="Previous month" onClick={() => step(-1)}><ChevronLeft size={16} /></button>
        <button className="btn" onClick={() => { const now = new Date(); setShown({ year: now.getFullYear(), month: now.getMonth() }); }}>Today</button>
        <button className="btn-icon" aria-label="Next month" onClick={() => step(1)}><ChevronRight size={16} /></button>
      </div>
      <div className="grid grid-cols-7 gap-px overflow-hidden rounded-xl border border-line bg-line text-xs">
        {WEEKDAYS.map((day) => <div key={day} className="bg-sunk px-2 py-1 font-label font-semibold tracking-[0.12em] text-faint uppercase">{day}</div>)}
        {monthGrid(shown.year, shown.month).flat().map(({ date, inMonth }) => {
          const key = dayKey(date);
          return (
            <div key={key} className={`min-h-20 space-y-1 bg-card p-1.5 ${inMonth ? "" : "opacity-40"}`}>
              <span className={`inline-block rounded px-1 ${key === today ? "bg-accent font-semibold text-[#1b0a05]" : "text-muted"}`}>{date.getDate()}</span>
              {(byDay.get(key) ?? []).map((service) => (
                <Link key={service.id} to={`/services/${service.id}`} className="block truncate rounded bg-hover px-1.5 py-0.5 text-fg hover:bg-line" title={`${service.title}, ${clock(service.scheduledAtMs)}`}>
                  {service.live && <span className="mr-1 text-accent">●</span>}{clock(service.scheduledAtMs)} {service.title}
                </Link>
              ))}
            </div>
          );
        })}
      </div>
    </section>
  );
}
