import { Effect, type ManagedRuntime, Semaphore } from "effect";
import { createContext } from "svelte";

import {
  Backend,
  type Change,
  type ColumnName,
  type Comparison,
  type Document,
  type Review,
  type TablePair,
} from "../platform/backend.ts";
import { Documents } from "../platform/documents.ts";
import type { Platform } from "../platform/platform.ts";
import {
  type Ignored,
  recallIgnored,
  recallRecent,
  rememberIgnored,
  rememberRecent,
} from "./memory.ts";
import { explainChange, explainOpen, explainSave } from "./problems.ts";

export type Section = "Overview" | "Choices" | "Formulas" | "Compare";

export interface Opened {
  readonly path: string;
  /** As it is in the file. */
  readonly document: Document;
  /** What someone approved since, but did not save. */
  readonly changes: readonly Change[];
  /** Of the document with these changes. */
  readonly review: Review;
}

type Notice =
  | { readonly _tag: "Problem"; readonly text: string }
  | { readonly _tag: "Saved"; readonly backup: string };

/** What the open document is compared with. */
type Other =
  | { readonly _tag: "Itself" }
  | { readonly _tag: "File"; readonly path: string; readonly document: Document };

/** Where someone is, and the column that they asked for. */
interface Place {
  readonly section: Section;
  readonly column?: ColumnName | undefined;
}

type Runtime = ManagedRuntime.ManagedRuntime<Platform, never>;

const read = (path: string) =>
  Documents.use((documents) => documents.read(path)).pipe(
    Effect.mapError((error) => explainOpen(path, error)),
  );

const review = (document: Document, changes: readonly Change[]) =>
  Backend.use((backend) => backend.review(document, changes)).pipe(Effect.mapError(explainChange));

const chooseUnless = (path: string | undefined) =>
  path === undefined
    ? Documents.use((documents) => documents.choose)
    : Effect.succeed<string | null>(path);

/** The open document, and what someone does with it. */
export class Session {
  opened = $state.raw<Opened>();
  other = $state.raw<Other>();
  recent = $state.raw<readonly string[]>([]);
  notice = $state.raw<Notice>();
  place = $state.raw<Place>({ section: "Overview" });
  #ignored = $state.raw<readonly (typeof Ignored.Type)[]>([]);
  #running = $state(0);
  readonly isBusy = $derived(this.#running > 0);
  readonly #runtime: Runtime;
  // Someone may click faster than the core answers, and no click may get lost.
  readonly #turn = Semaphore.makeUnsafe(1);

  constructor(runtime: Runtime) {
    this.#runtime = runtime;
  }

  /** Runs one thing after the other, and says what went wrong. */
  async #run(action: Effect.Effect<void, string, Platform>) {
    this.#running += 1;
    const fail = (text: string) => {
      this.notice = { _tag: "Problem", text };
    };
    const safe = action.pipe(
      Effect.catch((text) =>
        Effect.sync(() => {
          fail(text);
        }),
      ),
      Effect.catchDefect((defect) =>
        Effect.logError(defect).pipe(
          Effect.as("Something went wrong in this app."),
          Effect.map(fail),
        ),
      ),
    );
    await this.#runtime.runPromise(this.#turn.withPermit(safe));
    this.#running -= 1;
  }

  start = () =>
    this.#run(
      Effect.gen({ self: this }, function* () {
        this.recent = yield* recallRecent;
      }),
    );

  /** Shows a document only when all of it is there, because someone may click at once. */
  #load = Effect.fnUntraced({ self: this }, function* (path: string) {
    const document = yield* read(path);
    const reviewed = yield* review(document, []);
    const ignored = yield* recallIgnored(path);
    return () => {
      this.opened = { path, document, changes: [], review: reviewed };
      this.#ignored = ignored;
    };
  });

  /** Opens a document, or lets someone choose one. */
  open = (path?: string) =>
    this.#run(
      Effect.gen({ self: this }, function* () {
        this.notice = undefined;
        const chosen = yield* chooseUnless(path);
        if (chosen === null) {
          return;
        }
        const show = yield* this.#load(chosen);
        show();
        this.other = undefined;
        this.place = { section: "Overview" };
        this.recent = [chosen, ...this.recent.filter((other) => other !== chosen)];
        yield* rememberRecent(this.recent);
      }),
    );

  close = () => {
    this.opened = undefined;
    this.notice = undefined;
  };

  /** Shows a part of the document, and in it one column. */
  show = (section: Section, column?: ColumnName) => {
    this.place = { section, column };
  };

  /** Lets someone choose what to compare with. */
  chooseOther = () =>
    this.#run(
      Effect.gen({ self: this }, function* () {
        this.notice = undefined;
        const path = yield* chooseUnless(undefined);
        if (path !== null) {
          this.other = { _tag: "File", path, document: yield* read(path) };
        }
      }),
    );

  /** How the open document differs from the other one, or two tables from each other. */
  compare = (tables: TablePair | null): Promise<Comparison | undefined> => {
    const { opened, other } = this;
    if (opened === undefined || other === undefined) {
      return Promise.resolve(undefined);
    }
    const document = other._tag === "File" ? other.document : null;
    return this.#runtime.runPromise(
      Backend.use((backend) =>
        // The review has accepted the same changes.
        backend.compare(opened.document, opened.changes, document, tables).pipe(Effect.orDie),
      ),
    );
  };

  #change = (
    edit: (changes: readonly Change[]) => Effect.Effect<readonly Change[], never, Backend>,
  ) =>
    this.#run(
      Effect.gen({ self: this }, function* () {
        this.notice = undefined;
        if (this.opened === undefined) {
          return;
        }
        const changes = yield* edit(this.opened.changes);
        const reviewed = yield* review(this.opened.document, changes);
        this.opened = { ...this.opened, changes, review: reviewed };
      }),
    );

  /** Approves changes. They reach the file with `save`. */
  approve = (approved: readonly Change[]) =>
    this.#change(
      Effect.fnUntraced(function* (changes) {
        const { amend } = yield* Backend;
        return yield* Effect.reduce(approved, () => changes, amend);
      }),
    );

  /** Takes back a change that was approved. */
  undo = (change: Change) =>
    this.#change((changes) => Effect.succeed(changes.filter((other) => other !== change)));

  save = () =>
    this.#run(
      Effect.gen({ self: this }, function* () {
        this.notice = undefined;
        if (this.opened === undefined || this.opened.changes.length === 0) {
          return;
        }
        const { path, changes } = this.opened;
        const { save } = yield* Documents;
        const { backup } = yield* save(path, changes).pipe(
          Effect.mapError((error) => explainSave(path, error)),
        );
        const show = yield* this.#load(path);
        show();
        this.notice = { _tag: "Saved", backup };
      }),
    );

  isIgnored = ({ table, column }: ColumnName, text: string) =>
    this.#ignored.some(
      (other) => other.table === table && other.column === column && other.text === text,
    );

  #setIgnored = (values: readonly (typeof Ignored.Type)[]) => {
    this.#ignored = values;
    return this.#run(
      this.opened === undefined ? Effect.void : rememberIgnored(this.opened.path, values),
    );
  };

  ignore = ({ table, column }: ColumnName, text: string) =>
    this.#setIgnored([...this.#ignored, { table, column, text }]);

  /** Counts a value as missing again. */
  restore = ({ table, column }: ColumnName, text: string) =>
    this.#setIgnored(
      this.#ignored.filter(
        (other) => other.table !== table || other.column !== column || other.text !== text,
      ),
    );
}

/** The root provides it. */
export const [getSession, setSession] = createContext<Session>();
