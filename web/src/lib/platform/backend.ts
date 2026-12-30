import { Context, type Effect } from "effect";

// Generated from the Rust types.
import type {
  About,
  Change,
  ChangeError,
  Comparison,
  Document,
  Review,
  TablePair,
} from "./web/wasm/app_wasm.js";

export type * from "./web/wasm/app_wasm.js";

/** Your own application logic: `app-core`, in Rust. */
export class Backend extends Context.Service<
  Backend,
  {
    readonly about: Effect.Effect<About>;
    /** What to look at in a document, as it will be after these changes. */
    readonly review: (
      document: Document,
      changes: readonly Change[],
    ) => Effect.Effect<Review, ChangeError>;
    /** Adds a change to others. It replaces one about the same choice. */
    readonly amend: (changes: readonly Change[], change: Change) => Effect.Effect<Change[]>;
    /**
     * How a document, as it will be after these changes, differs from another one, or from itself if
     * there is none. Compares tables of the same name, or only the two that are given.
     */
    readonly compare: (
      document: Document,
      changes: readonly Change[],
      other: Document | null,
      tables: TablePair | null,
    ) => Effect.Effect<Comparison, ChangeError>;
  }
>()("web/lib/platform/Backend") {}
