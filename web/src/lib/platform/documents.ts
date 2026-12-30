import { Context, type Effect } from "effect";

import type { Change, Document } from "./backend.ts";
// Only the desktop app opens files, so these types come from there.
import type * as bindings from "./tauri/bindings.ts";

export type OpenError = bindings.OpenError;
export type SaveError = bindings.SaveError;

/** Grist documents in files. */
export class Documents extends Context.Service<
  Documents,
  {
    /** Lets someone choose a file. Null if they changed their mind. */
    readonly choose: Effect.Effect<string | null>;
    /** Reads what a document consists of. Never changes the file. */
    readonly read: (path: string) => Effect.Effect<Document, OpenError>;
    /** Writes all changes to the file or none, after making a copy of it. */
    readonly save: (
      path: string,
      changes: readonly Change[],
    ) => Effect.Effect<bindings.Saved, SaveError>;
  }
>()("web/lib/platform/Documents") {}
