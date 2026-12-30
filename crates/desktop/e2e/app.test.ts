import { copyFile, mkdtemp, readdir, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";
import process from "node:process";

import { beforeAll, describe, expect, test } from "vite-plus/test";

import { setUp, unavailable, withApp } from "./driver.ts";
import { findDifferences } from "./sqlite.ts";

// CI has to run these, so there a missing requirement is a failure.
if (unavailable !== undefined && process.env["CI"] !== undefined) {
  throw new Error(`Cannot run the desktop tests: ${unavailable}`);
}

const ORIGINAL = path.join(import.meta.dirname, "../../grist/tests/fixtures/studio.grist");

/** Gives a test a document that it may change. */
async function withDocument<T>(use: (file: string) => Promise<T>): Promise<T> {
  const folder = await mkdtemp(path.join(tmpdir(), "app-e2e-document-"));
  const file = path.join(folder, "studio.grist");
  try {
    await copyFile(ORIGINAL, file);
    return await use(file);
  } finally {
    await rm(folder, { recursive: true, force: true });
  }
}

/** Opens a document, adds "Margaret" to its assignees, saves, and returns what the app says. */
const addMargaret = (file: string) =>
  withApp(async ({ open, evaluate }) => {
    const click = (name: string, inside = "body") =>
      evaluate(`
        const buttons = [...document.querySelectorAll(${JSON.stringify(`${inside} button`)})];
        const button = buttons.find((one) => one.textContent.includes(${JSON.stringify(name)}));
        if (!button || button.disabled) return null;
        button.click();
        return true;
      `);

    await open("/");
    // The dialog belongs to the system, so this offers the file as one that was open before.
    await evaluate(`
      const value = ${JSON.stringify(JSON.stringify([file]))};
      return __TAURI_INTERNALS__.invoke("storage_set", { key: "recent", value }).then(() => true);
    `);
    await open("/");
    await click("studio.grist");
    await click("Choices", "nav");
    await click("Add", "#choices-Tasks-Assignee [aria-label=Margaret]");
    await click("Save");
    return evaluate(`return document.querySelector("[role=status]")?.textContent ?? null`);
  });

describe.skipIf(unavailable !== undefined)(`desktop app (${unavailable ?? "available"})`, () => {
  beforeAll(setUp);

  test("fulfils the platform contract", async () => {
    const results = await withDocument((file) =>
      withApp(async ({ open, evaluate }) => {
        await open(`/dev/contract?document=${encodeURIComponent(file)}`);
        return evaluate(`
          const items = document.querySelectorAll("[data-testid=results] li");
          return items.length > 0 ? [...items].map((item) => item.textContent.trim()) : null;
        `);
      }),
    );
    expect(results).not.toEqual([]);
    expect(results).toEqual((results as string[]).filter((result) => result.startsWith("ok:")));
  });

  // The app writes to files of another program, which nobody should lose anything from.
  test("adds a choice to a document and changes nothing else in the file", async () => {
    await withDocument(async (file) => {
      expect(await addMargaret(file)).toContain("Saved.");
      // The column, and its copy in the summary table.
      expect(findDifferences(ORIGINAL, file)).toEqual([
        "_grist_Tables_column 24 widgetOptions",
        "_grist_Tables_column 35 widgetOptions",
      ]);

      const folder = path.dirname(file);
      const others = (await readdir(folder)).filter((name) => name !== "studio.grist");
      expect(others).toEqual([expect.stringMatching(/^studio \(backup [\d .-]+\)\.grist$/u)]);
      const copies = others.map((name) => findDifferences(ORIGINAL, path.join(folder, name)));
      expect(copies).toEqual([[]]);
    });
  });
});
