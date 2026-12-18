import { api } from "@magi/backend/api";
import { useMutation, useQuery } from "convex/react";
import { Link } from "react-router";
import { useSafe } from "../lib/errors";
import { formatWhen, startOfToday } from "../lib/me";

export function Serving() {
  const safe = useSafe();
  const mine = useQuery(api.roster.mine, { fromMs: startOfToday() });
  const respond = useMutation(api.roster.respond);
  if (!mine?.length) return null;
  return (
    <section className="space-y-2" aria-label="You are serving">
      <h2 className="eyebrow">You're serving</h2>
      <ul className="divide-y divide-line overflow-hidden rounded-xl border border-line bg-card">
        {mine.map((slot) => (
          <li key={slot.id} className="flex flex-wrap items-center gap-x-4 gap-y-1 px-4 py-3">
            <Link to={`/services/${slot.serviceId}`} className="min-w-0 flex-1 hover:underline">
              <span className="font-medium">{slot.role}</span>
              <span className="meta-list text-sm text-muted"><span>{slot.title}</span><span>{formatWhen(slot.scheduledAtMs)}</span></span>
            </Link>
            {slot.status === "accepted" ? <span className="text-sm text-muted">Accepted</span> : slot.status === "declined" ? <span className="text-sm text-muted">Declined</span> : null}
            {slot.status !== "accepted" && <button className="btn-primary" onClick={() => void safe(respond)({ slotId: slot.id, status: "accepted" })}>Accept</button>}
            {slot.status !== "declined" && <button className="btn" onClick={() => void safe(respond)({ slotId: slot.id, status: "declined" })}>Decline</button>}
          </li>
        ))}
      </ul>
    </section>
  );
}
