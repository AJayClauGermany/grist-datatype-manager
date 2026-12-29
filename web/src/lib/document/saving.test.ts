import { expect, it } from "@effect/vitest";
import { screen } from "@testing-library/svelte";
import { beforeEach } from "vite-plus/test";

import { withScenarios } from "../mocks/index.ts";
import { WebPlatform } from "../platform/web/index.ts";
import { button, click, column, offered, open, value } from "../testing/app.ts";

beforeEach(() => {
  localStorage.clear();
});

it("says what the copy is called, and has nothing left to save", async () => {
  await open("Choices");
  await click("Remove", await value("Paused", await column("Projects · Status")));
  await click("Save");
  const status = await screen.findByRole("status");
  expect(status.textContent).toMatch(/studio \(backup [\d .-]+\)\.grist/u);
  expect(screen.queryByText(/not saved yet/u)).toBeNull();
  expect(await offered(await column("Projects · Status"))).not.toContain("Paused 0");
});

it("keeps the changes if Grist has the document open", async () => {
  await open("Choices", withScenarios(WebPlatform, ["open-elsewhere"]));
  await click("Add all");
  await click("Save");
  const alert = await screen.findByRole("alert");
  expect(alert.textContent).toContain("Close it in Grist first");
  expect(await screen.findByText("2 changes not saved yet")).toBeVisible();
});

it("asks before it discards changes", async () => {
  await open("Choices");
  await click("Add all");
  await screen.findByText("2 changes not saved yet");
  await click("Close");
  expect(await screen.findByText("Discard 2 changes?")).toBeVisible();
  await click("Discard");
  expect(await button("Open a document…")).toBeVisible();
});
