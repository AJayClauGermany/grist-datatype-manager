import { expect, it } from "@effect/vitest";
import { screen, waitFor } from "@testing-library/svelte";
import { Effect, Layer } from "effect";
import { KeyValueStore } from "effect/persistence";
import { beforeEach } from "vite-plus/test";

import { WebPlatform } from "#lib/platform/web/index.ts";
import { click, open, start } from "#lib/testing/app.ts";

beforeEach(() => {
  localStorage.clear();
});

it("shows its version", async () => {
  start();
  const version = await screen.findByText(/^Version/u);
  expect(version.textContent).toMatch(/^Version \d+\.\d+\.\d+$/u);
});

it("offers a document again that was open before", async () => {
  await open("Choices");
  await click("Close");
  await click("studio.grist");
  expect(await screen.findByRole("heading", { name: "How it fits together" })).toBeVisible();
});

it("scrolls to the column that someone selected", async () => {
  await open("Overview");
  await click("Assignee");
  const heading = await screen.findByRole("heading", { name: "Tasks · Assignee" });
  await waitFor(() => {
    expect(heading.getBoundingClientRect().top).toBeLessThan(innerHeight);
  });
  expect(scrollY).toBeGreaterThan(0);
});

// It showed the document before it had read what was ignored, and then went back to the overview.
it("stays where someone clicked right after opening", async () => {
  const Slow = Layer.effect(
    KeyValueStore.KeyValueStore,
    Effect.map(KeyValueStore.KeyValueStore, (store) => ({
      ...store,
      get: (key: string) => store.get(key).pipe(Effect.delay("100 millis")),
    })),
  );
  await open("Choices", Slow.pipe(Layer.provideMerge(WebPlatform)));
  await screen.findByRole("heading", { name: "Tasks · Assignee" });
  await expect(
    screen.findByRole("heading", { name: "How it fits together" }, { timeout: 500 }),
  ).rejects.toThrow("Unable to find");
});
