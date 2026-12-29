import { Arbitrary, Effect, Equal, Schema } from "effect";
import { HttpClient } from "effect/http";
import { KeyValueStore } from "effect/persistence";

import { Backend, type Change } from "./backend.ts";
import { Documents } from "./documents.ts";
import { Notifications } from "./notifications.ts";
import type { Platform } from "./platform.ts";

class Mismatch extends Schema.TaggedError<Mismatch, { readonly brand: unique symbol }>()(
  "Mismatch",
  {
    actual: Schema.Unknown,
    expected: Schema.Unknown,
  },
) {}

const expectEqual = (actual: unknown, expected: unknown) =>
  Equal.equals(actual, expected) ? Effect.void : Effect.fail(new Mismatch({ actual, expected }));

type Check = Effect.Effect<void, unknown, Platform>;

const saysItsVersion: Check = Effect.gen(function* () {
  const { version } = yield* Backend.use((backend) => backend.about);
  yield* expectEqual(/^\d+\.\d+\.\d+/u.test(version), true);
});

// The desktop tests give the page a copy of this file. In browsers, it is a sample.
const sample = () => new URLSearchParams(location.search).get("document") ?? "studio.grist";
const assignee = { table: "Tasks", column: "Assignee" };

const opensAndSaves: Check = Effect.gen(function* () {
  const { amend, compare, review } = yield* Backend;
  const documents = yield* Documents;
  const find = Effect.fn("contract.find")(function* () {
    const { choices } = yield* review(yield* documents.read(sample()), []);
    return choices.find(({ column }) => Equal.equals(column, assignee));
  });
  const { missing = [] } = (yield* find()) ?? {};
  yield* expectEqual(missing, [{ text: "Margaret", rows: 9, pages: [] }]);

  const colors = { fill: "#D0F4C5", text: null };
  const add: Change = { _tag: "Add", column: assignee, choice: "Margaret", colors };
  const changes = yield* amend([], add);
  const before = yield* documents.read(sample());
  const { backup } = yield* documents.save(sample(), changes);
  yield* expectEqual(backup.includes("backup"), true);

  const { choices = [] } = (yield* find()) ?? {};
  const added = { choice: "Margaret", colors, rows: 9, mentions: [] };
  yield* expectEqual(choices.at(-1), added);
  const { tables } = yield* compare(before, [], yield* documents.read(sample()), null);
  const changed = tables.flatMap(({ columns }) => columns).map(({ column }) => column.column);
  yield* expectEqual(changed, ["Assignee"]);
});

// The last one contains half of an emoji.
const saysWhyItCannotOpen: Check = Effect.gen(function* () {
  const { read, save } = yield* Documents;
  const missing = { _tag: "Missing" };
  yield* expectEqual(yield* Effect.flip(read("contract.grist")), missing);
  yield* expectEqual(yield* Effect.flip(read("contract\uD83D.grist")), missing);
  const reason = { _tag: "CannotOpen", reason: missing };
  yield* expectEqual(yield* Effect.flip(save("contract.grist", [])), reason);
});

const refusesWrongChanges: Check = Effect.gen(function* () {
  const { save } = yield* Documents;
  const remove: Change = { _tag: "Remove", column: assignee, choice: "Grace" };
  const reason = { _tag: "InUse", column: assignee, choice: "Grace", rows: 9 };
  yield* expectEqual(yield* Effect.flip(save(sample(), [remove])), { _tag: "Refused", reason });
});

const stores: Check = Effect.gen(function* () {
  const store = KeyValueStore.prefix(yield* KeyValueStore.KeyValueStore, "contract:");
  yield* store.clear;
  yield* expectEqual(yield* store.get("a"), undefined);
  yield* store.remove("a");

  yield* store.set("a", "1");
  yield* store.set("a", 'ünï\n"quoted"');
  yield* store.set("b", "2");
  yield* expectEqual(yield* store.get("a"), 'ünï\n"quoted"');
  yield* expectEqual((yield* store.keys).toSorted(), ["a", "b"]);

  yield* store.clear;
  yield* expectEqual(yield* store.size, 0);
});

// Half of an emoji, as in `"👋".slice(0, 1)`, is text in JavaScript but not in Rust. Storing it
// crashed the desktop app, while browsers replace it with "�".
const storesAnyText: Check = Effect.gen(function* () {
  const store = KeyValueStore.prefix(yield* KeyValueStore.KeyValueStore, "contract:");
  const isStored = Effect.fn("contract.isStored")(function* (text: string) {
    yield* store.set(text, text);
    const stored = yield* store.get(text);
    return stored?.toWellFormed() === text.toWellFormed();
  });
  yield* expectEqual(yield* isStored("a\uD83D"), true);
  const result = yield* Arbitrary.checkEffect(Arbitrary.schema(Schema.String), isStored);
  yield* expectEqual(Arbitrary.formatCheckFailure(result), undefined);
  yield* store.clear;
});

const fetches: Check = Effect.gen(function* () {
  const { status, text } = yield* HttpClient.get(`${location.origin}/icons/icon.svg`);
  yield* expectEqual(status, 200);
  yield* expectEqual((yield* text).includes("<svg"), true);
});

const reportsUnreachableServers: Check = HttpClient.get("http://localhost:1").pipe(
  Effect.flip,
  Effect.flatMap((error) => expectEqual(error.reason._tag, "TransportError")),
);

const notifies: Check = Notifications.use((notifications) =>
  notifications.send({ title: "Contract", body: "Notifications work." }),
);

/**
 * The behaviour every platform must share. Runs against the real thing everywhere: in a browser
 * with `pnpm e2e` and in the desktop app with `pnpm e2e:desktop`. Open `/dev/contract` to see it.
 */
export const contract = {
  "says its version": saysItsVersion,
  "opens and saves a document": opensAndSaves,
  "says why it cannot open a document": saysWhyItCannotOpen,
  "refuses wrong changes": refusesWrongChanges,
  "stores values": stores,
  "stores any text": storesAnyText,
  "fetches over HTTP": fetches,
  "reports unreachable servers": reportsUnreachableServers,
  "sends notifications": notifies,
} satisfies Record<string, Check>;
