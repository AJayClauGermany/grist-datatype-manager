import { Effect, Layer } from "effect";

import { Backend, type Document } from "../backend.ts";
import { call } from "../command.ts";
import { Documents, type OpenError } from "../documents.ts";
import studio from "./samples/studio.json?raw";
import template from "./samples/template.json?raw";
import { apply } from "./wasm/app_wasm.js";

const parse = (sample: string) =>
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- `app-grist` wrote it, and a test keeps it up to date
  JSON.parse(sample) as Document;

/**
 * Sample documents in memory, because browsers cannot write to a file in place. Real files are in
 * `crates/grist/tests/fixtures`. What is saved lasts until the page closes.
 */
export const WebDocuments = Layer.effect(
  Documents,
  Effect.gen(function* () {
    // Loads the module, which `apply` needs.
    yield* Backend;
    const files = new Map([
      ["studio.grist", parse(studio)],
      ["template.grist", parse(template)],
    ]);
    let chosen = 0;
    const find = (path: string): Effect.Effect<Document, OpenError> => {
      const document = files.get(path);
      return document === undefined ? Effect.fail({ _tag: "Missing" }) : Effect.succeed(document);
    };

    return {
      // There is no dialog, so this takes the next sample each time.
      choose: Effect.sync(() => {
        const names = [...files.keys()];
        const name = names[chosen % names.length] ?? null;
        chosen += 1;
        return name;
      }),
      read: find,
      save: (path, changes) =>
        find(path).pipe(
          Effect.mapError((reason) => ({ _tag: "CannotOpen", reason }) as const),
          Effect.flatMap((document) =>
            call("documents.save", () => apply(document, [...changes])).pipe(
              Effect.mapError((reason) => ({ _tag: "Refused", reason }) as const),
            ),
          ),
          Effect.map((document) => {
            files.set(path, document);
            return { backup: path.replace(/\.grist$/u, " (backup 2026-12-29 14.05.10).grist") };
          }),
        ),
    };
  }),
);
