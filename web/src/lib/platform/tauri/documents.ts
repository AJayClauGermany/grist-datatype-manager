import { Layer } from "effect";

import { call, compute } from "../command.ts";
import { Documents } from "../documents.ts";
import { commands } from "./bindings.ts";

/** Files on this computer, through `app-grist`. */
export const TauriDocuments = Layer.succeed(Documents, {
  choose: compute("documents.choose", () => commands.documentChoose()),
  read: (path) => call("documents.read", () => commands.documentRead(path.toWellFormed())),
  save: (path, changes) =>
    call("documents.save", () => commands.documentSave(path.toWellFormed(), [...changes])),
});
