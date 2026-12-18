import { expect, test } from "bun:test";
import { rosterMessage } from "./roles";

test("the team message lists each role and flags declines", () => {
  expect(rosterMessage("Sunday", "Sun, Dec 20, 10:00 AM", [{ role: "Keys", name: "Sam", status: "accepted" }, { role: "Drums", name: "Bo", status: "declined" }])).toBe("Sunday, Sun, Dec 20, 10:00 AM\nKeys: Sam\nDrums: Bo (needs a replacement)");
});
