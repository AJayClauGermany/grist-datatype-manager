import { expect, it } from "@effect/vitest";
import { screen, within } from "@testing-library/svelte";
import { beforeEach } from "vite-plus/test";

import { button, click, column, offered, open } from "../testing/app.ts";

beforeEach(() => {
  localStorage.clear();
});

it("takes over choices and colours from a template", async () => {
  await open("Compare");
  await click("With another document…");
  const status = await screen.findByRole("region", { name: "Status" });
  await click("Take over choices and colours", status);
  await screen.findByText("2 changes not saved yet");

  await click("Choices");
  const changed = await column("Projects · Status");
  expect(await offered(changed)).toEqual([
    "Planned 1",
    "Active 2",
    "Done 1",
    "Paused 0",
    "Archived 1",
    "Blocked 0",
  ]);
  const done = await button(/^Done/u, changed);
  expect(within(done).getByText("Done")).toHaveStyle({ backgroundColor: "#D0F4C5" });
});

it("says that a document is the same as itself", async () => {
  await open("Compare");
  await click("With another document…");
  await screen.findByText("With template.grist");
  await click("With another document…");
  expect(await screen.findByText("Both are the same.")).toBeVisible();
});
