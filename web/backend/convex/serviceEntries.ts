import { ConvexError, v } from "convex/values";
import type { Doc } from "./_generated/dataModel";
import { mutation, type MutationCtx } from "./_generated/server";
import { requirePermission } from "./lib/auth";
import { indexFields, itemByUid, logged, requireSong, setSongContent, versionByUid, versionFor } from "./lib/sequence";
import { sectionKind } from "./schema";
import { applyPatch, entriesOf, labelToSection, newId, type Entry } from "@magi/shared";

export const insertEntry = mutation({
  args: { itemId: v.string(), index: v.number(), sectionId: v.optional(v.string()), kind: v.optional(sectionKind), lyrics: v.optional(v.string()) },
  handler: async (ctx, { itemId, index, sectionId, kind, lyrics }) => {
    await editEntries(ctx, itemId, (entries, version) => {
      if (sectionId && !version.sections.some((s) => s.id === sectionId)) throw new ConvexError("That part isn't in this song");
      const entry: Entry = sectionId ? { id: newId(), sectionId } : { id: newId(), variation: { kind: kind ?? "tag", lyrics: lyrics ?? "" } };
      entries.splice(clamp(index, 0, entries.length), 0, entry);
    });
  },
});

export const moveEntry = mutation({
  args: { itemId: v.string(), entryId: v.string(), toIndex: v.number() },
  handler: async (ctx, { itemId, entryId, toIndex }) => {
    await editEntries(ctx, itemId, (entries) => {
      const from = entries.findIndex((e) => e.id === entryId);
      if (from < 0) return;
      const [entry] = entries.splice(from, 1);
      entries.splice(clamp(toIndex, 0, entries.length), 0, entry);
    });
  },
});

export const removeEntry = mutation({
  args: { itemId: v.string(), entryId: v.string() },
  handler: async (ctx, { itemId, entryId }) => {
    await editEntries(ctx, itemId, (entries) => {
      const index = entries.findIndex((e) => e.id === entryId);
      if (index >= 0) entries.splice(index, 1);
    });
  },
});

export const setEntryText = mutation({
  args: { itemId: v.string(), entryId: v.string(), label: v.optional(v.union(v.string(), v.null())), lyrics: v.optional(v.union(v.string(), v.null())) },
  handler: async (ctx, { itemId, entryId, label, lyrics }) => {
    await editEntries(ctx, itemId, (entries) => {
      const entry = entries.find((e) => e.id === entryId);
      if (!entry) return;
      const own = !entry.sectionId;
      const variation = { ...entry.variation };
      if (label !== undefined) {
        const parsed = label === null ? null : labelToSection(label);
        variation.kind = parsed?.kind ?? (own ? "other" : undefined);
        variation.number = parsed?.number;
        variation.name = parsed?.name;
      }
      if (lyrics !== undefined) variation.lyrics = lyrics ?? (own ? "" : undefined);
      const kept = Object.fromEntries(Object.entries(variation).filter(([, value]) => value !== undefined));
      entry.variation = Object.keys(kept).length ? kept : undefined;
    });
  },
});

export const promoteEntry = mutation({
  args: { itemId: v.string(), entryId: v.string() },
  handler: async (ctx, { itemId, entryId }) => {
    const user = await requirePermission(ctx, "editLibrary");
    const item = await itemByUid(ctx, itemId);
    if (item.content.kind !== "song") return;
    const song = await requireSong(ctx, item.content.songId);
    const version = await versionByUid(ctx, song.currentVersion);
    if (!version) return;
    const entries = entriesOf(item.content.arrangement, version).map((e) => ({ ...e }));
    const entry = entries.find((e) => e.id === entryId);
    if (!entry?.sectionId || !entry.variation) return;
    const sections = version.sections.map((s) => (s.id === entry.sectionId ? applyPatch(s.id, entry.variation, s) : s));
    delete entry.variation;
    await logged(ctx, "song", song.uid, () => setSongContent(ctx, song, { sections, arrangement: version.arrangement, background: version.background }, user._id));
    const content = { ...item.content, arrangement: entries };
    await logged(ctx, "service", item.serviceUid, () => ctx.db.patch(item._id, { content, ...indexFields(content) }));
  },
});

export const resetSequence = mutation({
  args: { itemId: v.string() },
  handler: async (ctx, { itemId }) => {
    await requirePermission(ctx, "arrange");
    const item = await itemByUid(ctx, itemId);
    if (item.content.kind !== "song") return;
    const content = { ...item.content, arrangement: undefined };
    await logged(ctx, "service", item.serviceUid, () => ctx.db.patch(item._id, { content, ...indexFields(content) }));
  },
});

async function editEntries(
  ctx: MutationCtx,
  itemId: string,
  edit: (entries: Entry[], version: Doc<"songVersions">) => void,
) {
  await requirePermission(ctx, "arrange");
  const item = await itemByUid(ctx, itemId);
  if (item.content.kind !== "song") throw new ConvexError("Only songs have parts");
  const version = await versionFor(ctx, item.content);
  if (!version) throw new ConvexError("This song is no longer in the library");
  const entries = entriesOf(item.content.arrangement, version).map((e) => ({ ...e }));
  edit(entries, version);
  const content = { ...item.content, arrangement: entries };
  await logged(ctx, "service", item.serviceUid, () => ctx.db.patch(item._id, { content, ...indexFields(content) }));
}

function clamp(n: number, min: number, max: number) {
  return Math.max(min, Math.min(max, Math.trunc(n)));
}
