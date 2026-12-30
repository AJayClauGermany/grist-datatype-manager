import { Effect, Option, Schema } from "effect";
import { KeyValueStore } from "effect/persistence";

/** A value of a column that someone does not want to add to its choices. */
export const Ignored = Schema.Struct({
  table: Schema.String,
  column: Schema.String,
  text: Schema.String,
});

/** A list that survives a restart. A full disk or a damaged file keeps nobody from working. */
const list = <A>(schema: Schema.Codec<A, unknown>) => {
  const lists = KeyValueStore.KeyValueStore.use((store) =>
    Effect.succeed(KeyValueStore.toSchemaStore(store, Schema.Array(schema))),
  );
  return {
    recall: (key: string) =>
      lists.pipe(
        Effect.flatMap((store) => store.get(key)),
        Effect.map(Option.getOrElse((): readonly A[] => [])),
        Effect.catch((error) => Effect.logWarning(error).pipe(Effect.as<readonly A[]>([]))),
      ),
    remember: (key: string, values: readonly A[]) =>
      lists.pipe(
        Effect.flatMap((store) => store.set(key, values)),
        Effect.ignore({ log: "Warn" }),
      ),
  };
};

const RECENT = "recent";
const MOST = 8;
const paths = list(Schema.String);

/** The documents that were open before, latest first. */
export const recallRecent = paths.recall(RECENT);

export const rememberRecent = (recent: readonly string[]) =>
  paths.remember(RECENT, recent.slice(0, MOST));

const ignored = list(Ignored);
const ignoredIn = (path: string) => `ignored:${path}`;

/** What was ignored in a document. */
export const recallIgnored = (path: string) => ignored.recall(ignoredIn(path));

export const rememberIgnored = (path: string, values: readonly (typeof Ignored.Type)[]) =>
  ignored.remember(ignoredIn(path), values);
