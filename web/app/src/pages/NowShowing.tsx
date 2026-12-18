import { api } from "@magi/backend/api";
import { useMutation, useQuery } from "convex/react";
import { useSafe } from "../lib/errors";

type Press = { label: string; action: { action: string; on?: boolean } };

const MOVE: Press[] = [
  { label: "Back", action: { action: "previous" } },
  { label: "Next", action: { action: "next" } },
];
const SCREEN: Press[] = [
  { label: "Black", action: { action: "black" } },
  { label: "Logo", action: { action: "logo" } },
];

function Remote() {
  const role = useQuery(api.remote.allowed);
  const safe = useSafe();
  const send = useMutation(api.remote.send);
  if (!role) return null;
  const presses = role === "operator" ? [...MOVE, ...SCREEN] : MOVE;
  return (
    <section className="space-y-2 border-t border-line pt-4" aria-label="Remote control">
      <p className="text-xs text-muted">
        Controls PALTO on the church computer. It must be running a service with cloud remote switched on in Settings →
        Cloud sync.
      </p>
      <div className="grid grid-cols-2 gap-2 sm:grid-cols-4">
        {presses.map(({ label, action }) => (
          <button key={label} className="btn" onClick={() => void safe(send)({ action })}>
            {label}
          </button>
        ))}
      </div>
    </section>
  );
}

export function NowShowing() {
  const now = useQuery(api.live.nowShowing);
  if (now === undefined) return <p className="text-muted">Loading…</p>;
  if (now === null) return <p className="text-muted">Nothing is on screen. This page follows PALTO during a service.</p>;
  return (
    <div className="space-y-6">
      <Remote />
      <p className="meta-list text-sm text-muted">
        <span>{now.serviceTitle}</span>
        {now.itemTitle && <span>{now.itemTitle}</span>}
        {now.section && <span>{now.section}</span>}
      </p>
      <p className={`text-3xl leading-snug font-semibold whitespace-pre-line md:text-5xl ${now.blank ? "text-muted" : ""}`}>
        {now.blank ? "Screen is blank" : now.text || " "}
      </p>
      {now.next && (
        <div className="border-t border-line pt-4">
          <p className="mb-1 text-xs font-semibold tracking-wide text-muted uppercase">Next</p>
          <p className="text-xl whitespace-pre-line text-muted">{now.next}</p>
        </div>
      )}
    </div>
  );
}
