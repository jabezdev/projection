import { ConvexError, v } from "convex/values";
import { mutation, query } from "./_generated/server";
import { requireDevice } from "./devices";
import { can, currentUser, remoteRole, requirePermission } from "./lib/auth";

const FRESH_MS = 10_000;
const MAX_QUEUED = 30;
const MAX_TAKEN = 20;
const MAX_BYTES = 1000;

export const allowed = query({
  args: {},
  handler: async (ctx) => {
    const user = await currentUser(ctx);
    return !!user && can(user.role, "remote") ? remoteRole(user.role) : null;
  },
});

export const send = mutation({
  args: { action: v.any() },
  handler: async (ctx, { action }) => {
    const user = await requirePermission(ctx, "remote");
    if (!action || typeof action !== "object" || typeof action.action !== "string" || JSON.stringify(action).length > MAX_BYTES) {
      throw new ConvexError("That is not an action PALTO understands");
    }
    const queued = await ctx.db.query("remoteCommands").withIndex("by_at").take(MAX_QUEUED);
    if (queued.length >= MAX_QUEUED) throw new ConvexError("PALTO is not picking up commands. Is the service running on the church computer with cloud remote on?");
    await ctx.db.insert("remoteCommands", { action, by: user.name ?? "Team member", role: remoteRole(user.role), at: Date.now() });
  },
});

export const take = mutation({
  args: { token: v.string() },
  handler: async (ctx, { token }) => {
    await requireDevice(ctx, token);
    const rows = await ctx.db.query("remoteCommands").withIndex("by_at").take(MAX_TAKEN);
    const fresh = Date.now() - FRESH_MS;
    const taken = rows;
    for (const row of taken) await ctx.db.delete(row._id);
    return taken.filter((row) => row.at >= fresh).map(({ action, by, role, at }) => ({ action, by, role, at }));
  },
});
