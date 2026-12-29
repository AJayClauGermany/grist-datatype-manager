import { Effect, Layer } from "effect";

import { Backend } from "../backend.ts";
import { compute } from "../command.ts";
import init, { about } from "./wasm/app_wasm.js";
import wasm from "./wasm/app_wasm_bg.wasm?url";

/** Runs `app-core` in the browser, as WebAssembly. */
export const WebBackend = Layer.effect(
  Backend,
  Effect.promise(() => init({ module_or_path: wasm })).pipe(
    Effect.as({
      about: compute("about", about),
    }),
  ),
);
