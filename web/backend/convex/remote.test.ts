import { expect, test } from "vitest";
import { backend, member } from "../test/members";
import { api } from "./_generated/api";

async function setup() {
  const t = backend();
  const admin = await member(t, "Admin", "admin");
  const { code } = await admin.mutation(api.devices.createPairingCode, {});
  const { token } = await t.mutation(api.devices.claimPairingCode, { code, deviceName: "Church PC" });
  return { t, admin, token };
}

test("a team member sends an action and the church computer takes it once", async () => {
  const { t, admin, token } = await setup();
  await admin.mutation(api.remote.send, { action: { action: "black", on: true } });
  const taken = await t.mutation(api.remote.take, { token });
  expect(taken).toHaveLength(1);
  expect(taken[0]).toMatchObject({ action: { action: "black", on: true }, by: "Admin", role: "operator" });
  expect(await t.mutation(api.remote.take, { token })).toEqual([]);
});

test("a leader may only move through the service, and a singer may not send at all", async () => {
  const { t, token } = await setup();
  const leader = await member(t, "Pastor", "leader");
  const singer = await member(t, "Singer", "singer");
  expect(await leader.query(api.remote.allowed, {})).toBe("presenter");
  expect(await singer.query(api.remote.allowed, {})).toBeNull();
  await leader.mutation(api.remote.send, { action: { action: "next" } });
  await expect(singer.mutation(api.remote.send, { action: { action: "next" } })).rejects.toThrow(/can't do this/);
  expect((await t.mutation(api.remote.take, { token }))[0].role).toBe("presenter");
});

test("old commands are dropped instead of being run late, and nonsense is refused", async () => {
  const { t, admin, token } = await setup();
  await t.run((ctx) => ctx.db.insert("remoteCommands", { action: { action: "next" }, by: "Admin", role: "operator", at: Date.now() - 60_000 }));
  expect(await t.mutation(api.remote.take, { token })).toEqual([]);
  await expect(admin.mutation(api.remote.send, { action: "next" })).rejects.toThrow(/not an action/);
  await expect(admin.mutation(api.remote.send, { action: { action: "stage_message", text: "x".repeat(2000) } })).rejects.toThrow(/not an action/);
  await expect(t.mutation(api.remote.take, { token: "nope" })).rejects.toThrow(/isn't paired/);
});

test("a backlog nobody collects stops growing", async () => {
  const { admin } = await setup();
  for (let i = 0; i < 30; i++) await admin.mutation(api.remote.send, { action: { action: "next" } });
  await expect(admin.mutation(api.remote.send, { action: { action: "next" } })).rejects.toThrow(/not picking up/);
});
