import { defineSchema, defineTable } from "convex/server";
import { v } from "convex/values";

export const role = v.union(
  v.literal("admin"),
  v.literal("librarian"),
  v.literal("leader"),
  v.literal("operator"),
  v.literal("singer"),
);

export const sectionKind = v.union(
  v.literal("verse"),
  v.literal("pre_chorus"),
  v.literal("chorus"),
  v.literal("bridge"),
  v.literal("intro"),
  v.literal("outro"),
  v.literal("tag"),
  v.literal("other"),
);

export const chordMark = v.object({ slide: v.number(), line: v.number(), column: v.number(), chord: v.string() });

const sectionFields = {
  number: v.optional(v.number()),
  name: v.optional(v.string()),
  color: v.optional(v.string()),
  chords: v.optional(v.array(chordMark)),
  lineLanguages: v.optional(v.array(v.string())),
  notes: v.optional(v.string()),
  slideNotes: v.optional(v.array(v.string())),
  background: v.optional(v.string()),
};

export const songAudio = v.object({
  mediaId: v.string(),
  autoplay: v.optional(v.boolean()),
  looping: v.optional(v.boolean()),
  volume: v.optional(v.number()),
  followLyrics: v.optional(v.boolean()),
});
export const lyricTiming = v.object({ entry: v.number(), slide: v.number(), atMs: v.number() });
export const namedArrangement = v.object({ id: v.string(), name: v.string(), sections: v.array(v.string()) });
export const titleSlide = v.object({ enabled: v.boolean(), subtitle: v.optional(v.string()), showCredits: v.optional(v.boolean()) });
export const endSlide = v.object({ enabled: v.boolean(), kind: v.union(v.literal("blank"), v.literal("marker"), v.literal("title")), text: v.optional(v.string()) });

export const section = v.object({ id: v.string(), kind: sectionKind, ...sectionFields, lyrics: v.string() });
export const sectionPatch = v.object({ kind: v.optional(sectionKind), ...sectionFields, lyrics: v.optional(v.string()) });
export const songLook = v.object({ id: v.optional(v.string()), changes: v.optional(v.record(v.string(), v.string())) });
const cueEffect = v.optional(v.object({ kind: v.string(), ms: v.number() }));
export const emphasisCue = v.object({
  id: v.string(), themeId: v.string(), fields: v.record(v.string(), v.string()), autoOutMs: v.optional(v.number()), sectionId: v.optional(v.string()), slide: v.number(),
  unit: v.optional(v.union(v.literal("line"), v.literal("slide"), v.literal("section"))), line: v.optional(v.number()), occurrence: v.optional(v.number()), auto: v.optional(v.boolean()),
  effects: v.optional(v.object({ in: cueEffect, hold: cueEffect, out: cueEffect })),
});
export const entry = v.object({ id: v.string(), sectionId: v.optional(v.string()), variation: v.optional(sectionPatch) });

export const credits = v.object({
  authors: v.optional(
    v.array(v.object({ name: v.string(), role: v.optional(v.union(v.literal("words"), v.literal("music"), v.literal("translation"))) })),
  ),
  copyright: v.optional(v.string()),
  ccli: v.optional(v.string()),
  publisher: v.optional(v.string()),
  year: v.optional(v.number()),
});

export const videoOptions = v.object({
  confidence: v.boolean(),
  looping: v.boolean(),
  start_ms: v.number(),
  end_ms: v.union(v.number(), v.null()),
  volume: v.number(),
  rate_percent: v.number(),
  fit: v.optional(v.union(v.literal("fit"), v.literal("fill"), v.literal("stretch"))),
  advance_ms: v.optional(v.number()),
});

const fit = v.union(v.literal("fit"), v.literal("fill"));
export const captureOptions = v.object({ projection: v.boolean(), confidence: v.boolean(), projection_fit: fit, confidence_fit: fit });

export const songContent = v.object({
  kind: v.literal("song"),
  songId: v.string(),
  versionId: v.optional(v.string()),
  key: v.optional(v.string()),
  arrangement: v.optional(v.array(entry)),
  arrangementId: v.optional(v.string()),
  cues: v.optional(v.array(emphasisCue)),
});

export const itemContent = v.union(
  songContent,
  v.object({ kind: v.literal("text"), steps: v.array(v.string()) }),
  v.object({ kind: v.literal("media"), mediaId: v.string(), options: videoOptions }),
  v.object({ kind: v.literal("presentation"), mediaId: v.optional(v.string()), sections: v.optional(v.array(v.object({ name: v.string(), start: v.number() }))) }),
  v.object({ kind: v.literal("capture"), options: captureOptions }),
  v.object({ kind: v.literal("scripture"), reference: v.string(), translation: v.string(), parallel: v.optional(v.string()), look: v.optional(v.string()) }),
  v.object({ kind: v.literal("header") }),
);

export const mediaKind = v.union(v.literal("image"), v.literal("video"), v.literal("audio"), v.literal("presentation"));

export const serviceItem = v.object({ id: v.string(), title: v.optional(v.string()), notes: v.optional(v.string()), background: v.optional(v.string()), content: itemContent });

export const templatePart = v.object({ id: v.string(), title: v.string(), optional: v.optional(v.boolean()), notes: v.optional(v.string()), items: v.array(serviceItem) });

export const templateFields = {
  name: v.string(),
  title: v.optional(v.string()),
  weekday: v.optional(v.number()),
  startMinutes: v.optional(v.number()),
  parts: v.array(templatePart),
};

export const recordKind = v.union(v.literal("song"), v.literal("service"), v.literal("template"), v.literal("media"));

export default defineSchema({
  users: defineTable({
    name: v.string(),
    role,
  }),

  songs: defineTable({
    uid: v.string(),
    title: v.string(),
    archived: v.boolean(),
    credits,
    key: v.optional(v.string()),
    tags: v.array(v.string()),
    notes: v.optional(v.string()),
    languages: v.optional(v.array(v.string())),
    music: v.optional(v.object({ capo: v.optional(v.number()), bpm: v.optional(v.number()), meter: v.optional(v.string()) })),
    currentVersion: v.string(),
    searchText: v.string(),
    updatedAt: v.number(),
    updatedBy: v.id("users"),
    seq: v.number(),
  })
    .index("by_uid", ["uid"])
    .index("by_seq", ["seq"])
    .searchIndex("search", { searchField: "searchText", filterFields: ["archived"] }),

  songVersions: defineTable({
    uid: v.string(),
    songUid: v.string(),
    number: v.number(),
    sections: v.array(section),
    arrangement: v.array(v.string()),
    background: v.optional(v.string()),
    cues: v.optional(v.array(emphasisCue)),
    look: v.optional(songLook),
    audio: v.optional(songAudio),
    timings: v.optional(v.array(lyricTiming)),
    arrangements: v.optional(v.array(namedArrangement)),
    autoChorus: v.optional(v.boolean()),
    titleSlide: v.optional(titleSlide),
    endSlide: v.optional(endSlide),
  })
    .index("by_uid", ["uid"])
    .index("by_song", ["songUid", "number"]),

  services: defineTable({
    uid: v.string(),
    scheduledAtMs: v.number(),
    title: v.string(),
    leaderId: v.optional(v.id("users")),
    leader: v.optional(v.string()),
    notes: v.optional(v.string()),
    endedAtMs: v.optional(v.number()),
    frozen: v.boolean(),
    liveDevice: v.optional(v.id("devices")),
    liveUntil: v.optional(v.number()),
    seq: v.number(),
  })
    .index("by_uid", ["uid"])
    .index("by_seq", ["seq"])
    .index("by_live", ["liveDevice"])
    .index("by_time", ["scheduledAtMs"]),

  serviceItems: defineTable({
    uid: v.string(),
    serviceUid: v.string(),
    position: v.number(),
    title: v.optional(v.string()),
    notes: v.optional(v.string()),
    background: v.optional(v.string()),
    content: itemContent,
    songUid: v.optional(v.string()),
    versionUid: v.optional(v.string()),
  })
    .index("by_uid", ["uid"])
    .index("by_service", ["serviceUid", "position"])
    .index("by_song", ["songUid"])
    .index("by_version", ["versionUid"]),

  media: defineTable({
    uid: v.string(),
    title: v.string(),
    kind: mediaKind,
    hash: v.optional(v.string()),
    tags: v.optional(v.array(v.string())),
    defaults: v.optional(videoOptions),
    storageId: v.optional(v.id("_storage")),
    size: v.optional(v.number()),
    seq: v.number(),
  })
    .index("by_uid", ["uid"])
    .index("by_hash", ["hash"])
    .index("by_seq", ["seq"]),

  templates: defineTable({ uid: v.string(), ...templateFields, seq: v.number() })
    .index("by_uid", ["uid"])
    .index("by_seq", ["seq"]),

  tombstones: defineTable({ kind: recordKind, uid: v.string(), seq: v.number() })
    .index("by_seq", ["seq"])
    .index("by_record", ["kind", "uid"]),

  syncClock: defineTable({ value: v.number() }),

  nowShowing: defineTable({
    deviceId: v.id("devices"),
    serviceId: v.string(),
    serviceTitle: v.string(),
    itemTitle: v.optional(v.string()),
    section: v.optional(v.string()),
    text: v.string(),
    next: v.optional(v.string()),
    blank: v.boolean(),
    updatedAt: v.number(),
  }).index("by_updated", ["updatedAt"]),

  edits: defineTable({
    uid: v.string(),
    recordUid: v.string(),
    atMs: v.number(),
    by: v.id("users"),
    label: v.optional(v.string()),
    change: v.any(),
  }).index("by_record", ["recordUid", "atMs"]),

  pairingCodes: defineTable({
    code: v.string(),
    userId: v.id("users"),
    expiresAt: v.number(),
  })
    .index("by_code", ["code"])
    .index("by_user", ["userId"]),

  devices: defineTable({
    name: v.string(),
    userId: v.id("users"),
    tokenHash: v.string(),
    pairedAt: v.number(),
    lastSeenAt: v.optional(v.number()),
  })
    .index("by_token_hash", ["tokenHash"])
    .index("by_user", ["userId"]),
});
