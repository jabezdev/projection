import { expect, test } from "vitest";
import { backend, member } from "../test/members";
import { api } from "./_generated/api";

const NOV_1 = Date.UTC(2026, 10, 1);

async function setup() {
  const t = backend();
  const admin = await member(t, "Admin", "admin");
  const singer = await member(t, "Sam", "singer");
  const serviceId = await admin.mutation(api.services.create, { scheduledAtMs: NOV_1, title: "Sunday" });
  const people = await admin.query(api.users.list, {});
  const sam = people.find((p) => p.name === "Sam")!;
  return { t, admin, singer, serviceId, sam };
}

test("whoever plans the service puts people in roles, and anyone on the team can read the roster", async () => {
  const { admin, singer, serviceId, sam } = await setup();
  await admin.mutation(api.roster.assign, { serviceId, role: "Worship leader", name: "Ann" });
  await admin.mutation(api.roster.assign, { serviceId, role: "Keys", name: "", userId: sam._id });
  const rows = await singer.query(api.roster.list, { serviceId });
  expect(rows.map((r) => `${r.role}:${r.name}:${r.status}`)).toEqual(["Worship leader:Ann:pending", "Keys:Sam:pending"]);
  expect(rows.map((r) => r.mine)).toEqual([false, true]);
  await expect(singer.mutation(api.roster.assign, { serviceId, role: "Drums", name: "Bo" })).rejects.toThrow();
});

test("a person answers for themselves, and cannot answer for someone else", async () => {
  const { admin, singer, serviceId, sam } = await setup();
  await admin.mutation(api.roster.assign, { serviceId, role: "Keys", name: "", userId: sam._id });
  await admin.mutation(api.roster.assign, { serviceId, role: "Drums", name: "Bo" });
  const [keys, drums] = await singer.query(api.roster.list, { serviceId });
  await singer.mutation(api.roster.respond, { slotId: keys.id, status: "accepted" });
  await expect(singer.mutation(api.roster.respond, { slotId: drums.id, status: "accepted" })).rejects.toThrow();
  await admin.mutation(api.roster.respond, { slotId: drums.id, status: "declined" });
  expect((await singer.query(api.roster.list, { serviceId })).map((r) => r.status)).toEqual(["accepted", "declined"]);
});

test("planning yourself counts as accepted, duplicates are refused, and removing a service clears its roster", async () => {
  const { t, admin, serviceId } = await setup();
  const [me] = (await admin.query(api.users.list, {})).filter((p) => p.name === "Admin");
  await admin.mutation(api.roster.assign, { serviceId, role: "Speaker", name: "", userId: me._id });
  expect((await admin.query(api.roster.list, { serviceId }))[0].status).toBe("accepted");
  await expect(admin.mutation(api.roster.assign, { serviceId, role: "Speaker", name: "admin" })).rejects.toThrow();
  await admin.mutation(api.services.remove, { serviceId });
  expect(await t.run((ctx) => ctx.db.query("roster").collect())).toEqual([]);
});

test("last time's team can be copied in as asked-again, and My services lists only what is ahead", async () => {
  const { admin, singer, serviceId, sam } = await setup();
  const next = await admin.mutation(api.services.create, { scheduledAtMs: NOV_1 + 7 * 86_400_000, title: "Next Sunday" });
  await admin.mutation(api.roster.assign, { serviceId, role: "Keys", name: "", userId: sam._id });
  await admin.mutation(api.roster.respond, { slotId: (await admin.query(api.roster.list, { serviceId }))[0].id, status: "accepted" });
  expect((await admin.query(api.roster.previous, { serviceId: next }))?.title).toBe("Sunday");
  expect(await admin.mutation(api.roster.copy, { serviceId: next, fromServiceId: serviceId })).toBe(1);
  expect(await admin.mutation(api.roster.copy, { serviceId: next, fromServiceId: serviceId })).toBe(0);
  const ahead = await singer.query(api.roster.mine, { fromMs: NOV_1 + 1 });
  expect(ahead.map((r) => `${r.title}:${r.status}`)).toEqual(["Next Sunday:pending"]);
});
