import { ConvexError, v } from "convex/values";
import type { Doc } from "./_generated/dataModel";
import { mutation, query, type QueryCtx } from "./_generated/server";
import { can, currentUser, requirePermission } from "./lib/auth";
import { serviceByUid } from "./lib/sequence";
import { rosterStatus } from "./schema";

const MAX_PER_SERVICE = 80;

async function slotsOf(ctx: QueryCtx, serviceId: string) {
  return ctx.db.query("roster").withIndex("by_service", (q) => q.eq("serviceUid", serviceId)).collect();
}

async function requireSlot(ctx: QueryCtx, slotId: Doc<"roster">["_id"]) {
  const slot = await ctx.db.get(slotId);
  if (!slot) throw new ConvexError("This person was already removed");
  return slot;
}

export const list = query({
  args: { serviceId: v.string() },
  handler: async (ctx, { serviceId }) => {
    await requirePermission(ctx, "view");
    const me = await currentUser(ctx);
    return (await slotsOf(ctx, serviceId)).map(({ _id, role, name, status, userId }) => ({ id: _id, role, name, status, mine: !!me && userId === me._id, linked: userId !== undefined }));
  },
});

export const mine = query({
  args: { fromMs: v.number() },
  handler: async (ctx, { fromMs }) => {
    const me = await currentUser(ctx);
    if (!me) return [];
    const slots = await ctx.db.query("roster").withIndex("by_user", (q) => q.eq("userId", me._id)).collect();
    const rows = await Promise.all(slots.map(async (slot) => ({ slot, service: await serviceByUid(ctx, slot.serviceUid) })));
    return rows
      .filter((row) => row.service && row.service.scheduledAtMs >= fromMs)
      .map(({ slot, service }) => ({ id: slot._id, role: slot.role, status: slot.status, serviceId: service!.uid, title: service!.title, scheduledAtMs: service!.scheduledAtMs }))
      .sort((a, b) => a.scheduledAtMs - b.scheduledAtMs);
  },
});

export const assign = mutation({
  args: { serviceId: v.string(), role: v.string(), name: v.string(), userId: v.optional(v.id("users")) },
  handler: async (ctx, { serviceId, role, name, userId }) => {
    const user = await requirePermission(ctx, "arrange");
    if (!(await serviceByUid(ctx, serviceId))) throw new ConvexError("Service not found");
    const person = userId ? await ctx.db.get(userId) : null;
    if (userId && !person) throw new ConvexError("That person has no account");
    const label = (person?.name || name).trim();
    if (!role.trim()) throw new ConvexError("Choose a role");
    if (!label) throw new ConvexError("Enter a name");
    const existing = await slotsOf(ctx, serviceId);
    if (existing.length >= MAX_PER_SERVICE) throw new ConvexError("This service has a full team already");
    if (existing.some((s) => s.role === role.trim() && s.name.toLowerCase() === label.toLowerCase())) throw new ConvexError(`${label} is already ${role.trim()}`);
    const position = (existing[existing.length - 1]?.position ?? 0) + 1;
    return ctx.db.insert("roster", { serviceUid: serviceId, role: role.trim(), name: label, userId, status: userId && userId === user._id ? "accepted" : "pending", position });
  },
});

export const remove = mutation({
  args: { slotId: v.id("roster") },
  handler: async (ctx, { slotId }) => {
    await requirePermission(ctx, "arrange");
    await ctx.db.delete((await requireSlot(ctx, slotId))._id);
  },
});

export const respond = mutation({
  args: { slotId: v.id("roster"), status: rosterStatus },
  handler: async (ctx, { slotId, status }) => {
    const user = await currentUser(ctx);
    if (!user) throw new ConvexError("Not signed in");
    const slot = await requireSlot(ctx, slotId);
    if (slot.userId !== user._id && !can(user.role, "arrange")) throw new ConvexError("Only the person asked, or whoever plans the service, can answer");
    await ctx.db.patch(slot._id, { status });
  },
});

export const copy = mutation({
  args: { serviceId: v.string(), fromServiceId: v.string() },
  handler: async (ctx, { serviceId, fromServiceId }) => {
    await requirePermission(ctx, "arrange");
    if (!(await serviceByUid(ctx, serviceId))) throw new ConvexError("Service not found");
    const have = await slotsOf(ctx, serviceId);
    let position = have[have.length - 1]?.position ?? 0;
    let added = 0;
    for (const slot of await slotsOf(ctx, fromServiceId)) {
      if (have.some((s) => s.role === slot.role && s.name === slot.name) || have.length + added >= MAX_PER_SERVICE) continue;
      await ctx.db.insert("roster", { serviceUid: serviceId, role: slot.role, name: slot.name, userId: slot.userId, status: "pending", position: ++position });
      added++;
    }
    return added;
  },
});

export const previous = query({
  args: { serviceId: v.string() },
  handler: async (ctx, { serviceId }) => {
    await requirePermission(ctx, "view");
    const service = await serviceByUid(ctx, serviceId);
    if (!service) return null;
    const earlier = await ctx.db.query("services").withIndex("by_time", (q) => q.lt("scheduledAtMs", service.scheduledAtMs)).order("desc").take(20);
    for (const other of earlier) if ((await slotsOf(ctx, other.uid)).length) return { id: other.uid, title: other.title, scheduledAtMs: other.scheduledAtMs };
    return null;
  },
});
