import { Layer } from "effect";

import { Backend } from "../backend.ts";
import { call, compute } from "../command.ts";
import { commands } from "./bindings.ts";

/**
 * Calls the Rust commands. Does not compile if `Backend` and the generated bindings disagree.
 *
 * Call `toWellFormed` on text that people type in. Rust rejects half an emoji, which browsers replace
 * for WebAssembly, but only in plain text: inside an object, `platform/web` has to do the same. All
 * text in documents and changes comes from Rust.
 */
export const TauriBackend = Layer.succeed(Backend, {
  about: compute("about", () => commands.about()),
  review: (document, changes) => call("review", () => commands.review(document, [...changes])),
  amend: (changes, change) => compute("amend", () => commands.amend([...changes], change)),
  compare: (document, changes, other, tables) =>
    call("compare", () => commands.compare(document, [...changes], other, tables)),
});
