import { Effect, Layer } from "effect";

import { Backend } from "../backend.ts";
import { call, compute } from "../command.ts";
import init, { about, amend, compare, review } from "./wasm/app_wasm.js";
import wasm from "./wasm/app_wasm_bg.wasm?url";

/** Runs `app-core` in the browser, as WebAssembly. */
export const WebBackend = Layer.effect(
  Backend,
  Effect.promise(() => init({ module_or_path: wasm })).pipe(
    Effect.as({
      about: compute("about", about),
      review: (document, changes) => call("review", () => review(document, [...changes])),
      amend: (changes, change) => compute("amend", () => amend([...changes], change)),
      compare: (document, changes, other, tables) =>
        call("compare", () => compare(document, [...changes], other, tables)),
    }),
  ),
);
