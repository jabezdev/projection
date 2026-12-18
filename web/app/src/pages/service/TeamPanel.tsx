import { api } from "@magi/backend/api";
import type { Id } from "@magi/backend/dataModel";
import { TEAM_ROLES, rosterMessage } from "@magi/shared";
import { useMutation, useQuery } from "convex/react";
import { useState } from "react";
import { useSafe } from "../../lib/errors";
import { formatWhen, useMe } from "../../lib/me";
import type { Service } from "./types";

const LABEL = { pending: "Not answered", accepted: "Accepted", declined: "Declined" } as const;

export function TeamPanel({ service }: { service: Service }) {
  const me = useMe();
  const safe = useSafe();
  const rows = useQuery(api.roster.list, { serviceId: service.id });
  const people = useQuery(api.users.list);
  const previous = useQuery(api.roster.previous, { serviceId: service.id });
  const assign = useMutation(api.roster.assign);
  const remove = useMutation(api.roster.remove);
  const respond = useMutation(api.roster.respond);
  const copy = useMutation(api.roster.copy);
  const [role, setRole] = useState(TEAM_ROLES[0]);
  const [name, setName] = useState("");
  const [copied, setCopied] = useState(false);
  if (rows === undefined) return <p className="text-muted">Loading…</p>;
  const linked = people?.find((p) => p.name.toLowerCase() === name.trim().toLowerCase());
  const add = async () => {
    if (!name.trim()) return;
    if (await safe(assign)({ serviceId: service.id, role, name: name.trim(), userId: linked?._id as Id<"users"> | undefined }) !== undefined) setName("");
  };
  const share = async () => {
    await navigator.clipboard.writeText(rosterMessage(service.title, formatWhen(service.scheduledAtMs), rows));
    setCopied(true);
    setTimeout(() => setCopied(false), 2000);
  };

  return (
    <section className="space-y-3" aria-label="Team">
      {rows.length === 0 ? <p className="text-sm text-muted">Nobody is scheduled yet.</p> : (
        <ul className="divide-y divide-line overflow-hidden rounded-xl border border-line bg-card">
          {rows.map((row) => (
            <li key={row.id} className="flex flex-wrap items-center gap-x-4 gap-y-1 px-4 py-2.5">
              <span className="w-36 shrink-0 text-sm text-faint">{row.role}</span>
              <span className="min-w-0 flex-1 font-medium">{row.name}{row.mine && <span className="ml-2 text-xs text-muted">you</span>}</span>
              <span className={`text-sm ${row.status === "declined" ? "text-accent" : "text-muted"}`}>{LABEL[row.status]}</span>
              {(row.mine || me.can.arrange) && row.status !== "accepted" && <button className="btn" onClick={() => void safe(respond)({ slotId: row.id as Id<"roster">, status: "accepted" })}>{row.mine ? "Accept" : "Mark accepted"}</button>}
              {(row.mine || me.can.arrange) && row.status !== "declined" && <button className="btn" onClick={() => void safe(respond)({ slotId: row.id as Id<"roster">, status: "declined" })}>{row.mine ? "Decline" : "Mark declined"}</button>}
              {me.can.arrange && <button className="btn-icon" aria-label={`Remove ${row.name}`} onClick={() => void safe(remove)({ slotId: row.id as Id<"roster"> })}>✕</button>}
            </li>
          ))}
        </ul>
      )}
      {me.can.arrange && (
        <form className="card flex flex-wrap items-center gap-2" onSubmit={(e) => { e.preventDefault(); void add(); }}>
          <input aria-label="Role" list="team-roles" value={role} onChange={(e) => setRole(e.target.value)} />
          <datalist id="team-roles">{TEAM_ROLES.map((r) => <option key={r} value={r} />)}</datalist>
          <input aria-label="Person" list="team-people" className="min-w-0 flex-1" placeholder="Name, or pick someone with an account" value={name} onChange={(e) => setName(e.target.value)} />
          <datalist id="team-people">{(people ?? []).map((p) => <option key={p._id} value={p.name} />)}</datalist>
          <button className="btn-primary" disabled={!name.trim()}>Add</button>
        </form>
      )}
      <div className="flex flex-wrap items-center gap-2">
        {me.can.arrange && previous && <button className="btn" onClick={() => void safe(copy)({ serviceId: service.id, fromServiceId: previous.id })}>Copy the team from “{previous.title}”, {formatWhen(previous.scheduledAtMs)}</button>}
        {rows.length > 0 && <button className="btn" onClick={() => void share()}>{copied ? "Copied" : "Copy as a message"}</button>}
      </div>
      {me.can.arrange && <p className="text-xs text-muted">People with an account see their own turn under Services and can accept or decline there. Anyone else is a name on the list: mark their answer yourself.</p>}
    </section>
  );
}
