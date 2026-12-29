import { Context, type Effect } from "effect";

// Generated from the Rust types.
import type { About } from "./web/wasm/app_wasm.js";

/** Your own application logic: `app-core`, in Rust. */
export class Backend extends Context.Service<
  Backend,
  {
    readonly about: Effect.Effect<About>;
  }
>()("web/lib/platform/Backend") {}
