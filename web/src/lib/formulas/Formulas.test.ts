import { expect, it } from "@effect/vitest";

import { column, open, textOf } from "../testing/app.ts";

it("says why a formula cannot work, and what a slow one does", async () => {
  await open("Formulas");
  const cost = textOf(await column("Tasks · Cost"));
  expect(cost).toContain("Mistake: Tasks has no column Hourz.");
  const hours = textOf(await column("Projects · Open hours"));
  expect(hours).toContain("it goes through 40 rows of Tasks");
  expect(hours).toContain("Tasks.lookupRecords(Project=rec)");
});
