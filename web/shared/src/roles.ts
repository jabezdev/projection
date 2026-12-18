export const TEAM_ROLES = ["Worship leader", "Vocals", "Keys", "Acoustic guitar", "Electric guitar", "Bass", "Drums", "Sound", "Projection", "Camera", "Stream", "Speaker", "Host", "Prayer"];

export type RosterStatus = "pending" | "accepted" | "declined";

export function rosterMessage(title: string, whenText: string, rows: { role: string; name: string; status: RosterStatus }[]): string {
  const lines = rows.map((row) => `${row.role}: ${row.name}${row.status === "declined" ? " (needs a replacement)" : ""}`);
  return [`${title}, ${whenText}`, ...lines].join("\n");
}
