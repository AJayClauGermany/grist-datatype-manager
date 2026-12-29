import { expect, it } from "@effect/vitest";
import { screen, within } from "@testing-library/svelte";
import { userEvent } from "@testing-library/user-event";
import { Effect, Layer } from "effect";
import { beforeEach } from "vite-plus/test";

import type { Document } from "../platform/backend.ts";
import { Documents } from "../platform/documents.ts";
import { WebPlatform } from "../platform/web/index.ts";
import { button, click, column, offered, open, value } from "../testing/app.ts";

beforeEach(() => {
  localStorage.clear();
});

const forget = (all: Document): Document => ({
  ...all,
  tables: all.tables.map((table) => ({
    ...table,
    columns: table.columns.map((one) => ({
      ...one,
      cells: {
        ...one.cells,
        texts: one.cells.texts.filter(({ text }) => text !== "Archived"),
      },
    })),
  })),
});

const Unused = Layer.effect(
  Documents,
  Effect.map(Documents, (documents) => ({
    ...documents,
    read: (path: string) => documents.read(path).pipe(Effect.map((all) => forget(all))),
  })),
);

it("adds a missing value as the last choice", async () => {
  await open("Choices");
  const assignee = await column("Tasks · Assignee");
  await click("Add", await value("Margaret", assignee));

  await within(assignee).findByRole("button", { name: /^Margaret/u });
  expect(await offered(assignee)).toEqual(["Ada 8", "Grace 9", "Linus 9", "Margaret 9"]);
  expect(within(assignee).queryByRole("region", { name: "Missing" })).toBeNull();
  expect(await screen.findByText("1 change not saved yet")).toBeVisible();
});

it("counts every click, however fast", async () => {
  await open("Choices");
  const adds = await screen.findAllByRole("button", { name: "Add" });
  for (const add of adds) {
    add.click();
  }
  expect(await screen.findByText("5 changes not saved yet")).toBeVisible();
});

it("remembers what was ignored, until someone asks again", async () => {
  await open("Choices");
  const contributors = await column("Projects · Contributors");
  await click("Ignore", await value("Dennis", contributors));
  await within(contributors).findByText("1 value ignored");

  await click("Close");
  await click("studio.grist");
  expect(await button("4 values are missing from the choices")).toBeVisible();
  await click("Choices");
  const again = await column("Projects · Contributors");
  await userEvent.click(await within(again).findByText("1 value ignored"));
  await click("Ask again", await value("Dennis", again));
  expect(await within(again).findByText("2 values are not in the list. Add?")).toBeVisible();
});

it("says which formula mentions a choice that no row has", async () => {
  await open("Choices", Unused.pipe(Layer.provideMerge(WebPlatform)));
  const archived = await value("Archived", await column("Projects · Status"));
  expect(await within(archived).findByText(/Projects · Late\s+mentions it/u)).toBeVisible();
});

it("shows a new background at once, with text that stays readable", async () => {
  await open("Choices");
  const status = await column("Projects · Status");
  await click(/^Paused/u, status);
  await click("Background #740206", status);
  const changed = await within(status).findByRole("group", { name: "Paused" });
  expect(within(changed).getByText("Paused")).toHaveStyle({
    backgroundColor: "#740206",
    color: "#e8e8e8",
  });
});
