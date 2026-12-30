/* tslint:disable */
/* eslint-disable */
/**
 * A Grist document, as far as this app is concerned.
 */
export interface Document {
    /**
     * The name of the file, without ".grist".
     */
    name: string;
    /**
     * Its tables, in the order in which they were made. Those of Grist itself are left out.
     */
    tables: Table[];
}

/**
 * A `Result`, looking the same as one from a Tauri command.
 */
export type Outcome<T, E> = { status: "ok"; data: T } | { status: "error"; error: E };

/**
 * A choice.
 */
export interface ChoiceReview {
    /**
     * The choice.
     */
    choice: string;
    /**
     * Its colours.
     */
    colors: Colors;
    /**
     * How many rows have it.
     */
    rows: number;
    /**
     * The formulas that contain it as text. They could depend on it.
     */
    mentions: ColumnName[];
}

/**
 * A colour such as "#16B378". Parsing is the only way to get one.
 */
export type Color = string;

/**
 * A column that a formula reads.
 */
export interface Read {
    /**
     * The column.
     */
    column: ColumnName;
    /**
     * How it gets there.
     */
    reach: Reach;
}

/**
 * A column.
 */
export interface Column {
    /**
     * Its row in Grist's list of columns.
     */
    id: number;
    /**
     * What formulas call it.
     */
    name: string;
    /**
     * What people call it.
     */
    label: string;
    /**
     * What it is there for.
     */
    role: Role;
    /**
     * Which values belong in it.
     */
    kind: Kind;
    /**
     * What calculates it, if anything does.
     */
    formula: Formula | null;
    /**
     * How Grist shows it, as JSON. Also contains the choices.
     */
    options: string;
    /**
     * Pages that show it in their own way.
     */
    pages: Page[];
    /**
     * The column that a summary table groups by, which this one is a copy of.
     */
    copies: ColumnName | null;
    /**
     * What was found in its cells.
     */
    cells: Cells;
}

/**
 * A column.
 */
export interface ColumnReview {
    /**
     * What formulas call it.
     */
    name: string;
    /**
     * What people call it.
     */
    label: string;
    /**
     * Which values belong in it.
     */
    kind: Kind;
    /**
     * When its formula runs, if it has one.
     */
    runs: Runs | null;
    /**
     * Cells without a value.
     */
    empty: number;
    /**
     * Cells whose formula failed.
     */
    errors: number;
    /**
     * Cells with a value that does not belong there.
     */
    misfits: number;
    /**
     * Texts that match no row of the table that it refers to.
     */
    strays: Text[];
    /**
     * What all texts have in common, if another type would fit better.
     */
    suggestion: Pattern | null;
    /**
     * The formulas that read it.
     */
    read_by: ColumnName[];
}

/**
 * A formula.
 */
export interface FormulaReview {
    /**
     * The column that it calculates.
     */
    column: ColumnName;
    /**
     * What people call it.
     */
    label: string;
    /**
     * The formula.
     */
    code: string;
    /**
     * When it runs.
     */
    runs: Runs;
    /**
     * About how long it takes for all rows, or for a new one if it runs on a trigger.
     */
    milliseconds: number;
    /**
     * The same as a word.
     */
    weight: Weight;
    /**
     * In how many rows it failed when Grist calculated it last.
     */
    errors: number;
    /**
     * The columns that it reads.
     */
    reads: Read[];
    /**
     * Why it cannot work.
     */
    faults: Fault[];
    /**
     * What takes time in it.
     */
    slow: Slow[];
}

/**
 * A page with settings of its own for a column.
 */
export interface Page {
    /**
     * Its row in Grist's list of fields.
     */
    id: number;
    /**
     * What people call the page.
     */
    title: string;
    /**
     * Used instead of the options of the column.
     */
    options: string;
}

/**
 * A table.
 */
export interface Table {
    /**
     * What formulas call it.
     */
    name: string;
    /**
     * What people call it.
     */
    title: string;
    /**
     * How many rows it has.
     */
    rows: number;
    /**
     * The table that it sums up, if it is a summary table.
     */
    summarizes: string | null;
    /**
     * Its columns, in the order in which Grist shows them.
     */
    columns: Column[];
}

/**
 * A table.
 */
export interface TableReview {
    /**
     * What formulas call it.
     */
    name: string;
    /**
     * What people call it.
     */
    title: string;
    /**
     * How many rows it has.
     */
    rows: number;
    /**
     * The table that it sums up, if it is a summary table.
     */
    summarizes: string | null;
    /**
     * Its columns.
     */
    columns: ColumnReview[];
}

/**
 * A text, and how often it is there.
 */
export interface Text {
    /**
     * The text.
     */
    text: string;
    /**
     * The number of rows that have it.
     */
    rows: number;
}

/**
 * A value that is not a choice.
 */
export interface Missing {
    /**
     * The value.
     */
    text: string;
    /**
     * How many rows have it.
     */
    rows: number;
    /**
     * Pages with choices of their own that miss it, if the column offers it. Otherwise empty.
     */
    pages: string[];
}

/**
 * How a formula gets to a value. Later ones are more work, and change more often.
 */
export type Reach = "Row" | "Reference" | "Lookup" | "Table";

/**
 * How much time a formula takes for all rows.
 */
export type Weight = "Light" | "Moderate" | "Heavy";

/**
 * How two columns differ.
 */
export interface ColumnComparison {
    /**
     * The column in the open document.
     */
    column: ColumnName;
    /**
     * What is different.
     */
    differences: Difference[];
    /**
     * Takes over choices and colours from the other column. Empty if there is nothing to take.
     */
    changes: Change[];
}

/**
 * How two documents differ.
 */
export interface Comparison {
    /**
     * Tables that only the open document has.
     */
    only_here: string[];
    /**
     * Tables that only the other document has.
     */
    only_there: string[];
    /**
     * Tables that both have, if something in them is different.
     */
    tables: TableComparison[];
}

/**
 * How two tables differ.
 */
export interface TableComparison {
    /**
     * Which tables these are.
     */
    tables: TablePair;
    /**
     * Columns that only the table in the open document has.
     */
    only_here: string[];
    /**
     * Columns that only the other table has.
     */
    only_there: string[];
    /**
     * Columns that both have, if they are different.
     */
    columns: ColumnComparison[];
}

/**
 * One table depends on another one.
 */
export interface Link {
    /**
     * The table that depends.
     */
    from: string;
    /**
     * The table that it depends on.
     */
    to: string;
    /**
     * Columns that refer to its rows.
     */
    references: string[];
    /**
     * Columns whose formula reads it.
     */
    formulas: string[];
}

/**
 * Something that a person approved.
 */
export type Change = { _tag: "Add"; column: ColumnName; choice: string; colors: Colors } | { _tag: "Remove"; column: ColumnName; choice: string } | { _tag: "Paint"; column: ColumnName; choice: string; colors: Colors };

/**
 * Something that is different in a column.
 */
export type Difference = { _tag: "Type"; here: Kind; there: Kind } | { _tag: "Formula"; here: Formula | null; there: Formula | null } | { _tag: "Label"; here: string; there: string } | { _tag: "MissingChoice"; choice: string; colors: Colors } | { _tag: "ExtraChoice"; choice: string; colors: Colors } | { _tag: "Colors"; choice: string; here: Colors; there: Colors };

/**
 * The choices of a column.
 */
export interface ChoicesReview {
    /**
     * The column.
     */
    column: ColumnName;
    /**
     * What people call it.
     */
    label: string;
    /**
     * What it offers, in its order.
     */
    choices: ChoiceReview[];
    /**
     * What rows have, but it does not offer. The most frequent ones come first.
     */
    missing: Missing[];
    /**
     * Whether Grist wrote something that this app cannot read, and so does not change.
     */
    is_unreadable: boolean;
}

/**
 * The colours of a choice. Without one, Grist uses its standard colour.
 */
export interface Colors {
    /**
     * The background.
     */
    fill: Color | null;
    /**
     * The text on it.
     */
    text: Color | null;
}

/**
 * Two tables with different names that belong together.
 */
export interface TablePair {
    /**
     * The table in the open document.
     */
    here: string;
    /**
     * The table in the other one.
     */
    there: string;
}

/**
 * What `apply` returns.
 */
export type DocumentOutcome = Outcome<Document, ChangeError>;

/**
 * What `compare` returns.
 */
export type ComparisonOutcome = Outcome<Comparison, ChangeError>;

/**
 * What `review` returns.
 */
export type ReviewOutcome = Outcome<Review, ChangeError>;

/**
 * What a column is there for.
 */
export type Role = "Content" | "Style";

/**
 * What all texts of a column have in common.
 */
export type Pattern = "Numbers" | "Dates" | "Repeats";

/**
 * What calculates a column.
 */
export interface Formula {
    /**
     * The formula, in Python.
     */
    code: string;
    /**
     * When it is calculated.
     */
    runs: Runs;
}

/**
 * What someone should know about a document.
 */
export interface Review {
    /**
     * Every table.
     */
    tables: TableReview[];
    /**
     * How tables depend on each other. Summary tables only depend on the table that they sum up.
     */
    links: Link[];
    /**
     * Every column with choices, except for copies in summary tables, which follow the original.
     */
    choices: ChoicesReview[];
    /**
     * Every formula, with the heaviest first.
     */
    formulas: FormulaReview[];
}

/**
 * What takes time in a formula.
 */
export type Slow = { _tag: "WholeTable"; line: number; table: string; rows: number; lookup: string | null } | { _tag: "LookupInLoop"; line: number; table: string; times: number } | { _tag: "RepeatedLookup"; line: number; lookup: string } | { _tag: "Waits"; line: number } | { _tag: "Clock"; line: number } | { _tag: "Network"; line: number } | { _tag: "WholeRecord"; line: number } | { _tag: "Function"; line: number; name: string };

/**
 * What the app says about itself.
 */
export interface About {
    /**
     * The version, such as "0.1.0".
     */
    version: string;
}

/**
 * What was found in the cells of a column.
 */
export interface Cells {
    /**
     * Cells without a value.
     */
    empty: number;
    /**
     * Cells whose formula failed.
     */
    errors: number;
    /**
     * Cells with a value that does not belong in this kind of column.
     */
    misfits: number;
    /**
     * How many different values there are.
     */
    distinct: number;
    /**
     * How many entries all lists have together.
     */
    entries: number;
    /**
     * The values, if this column has choices. If it refers to a table, texts that match no row.
     */
    texts: Text[];
    /**
     * What all of its texts have in common.
     */
    pattern: Pattern | null;
}

/**
 * When a formula is calculated.
 */
export type Runs = "Always" | "OnTrigger";

/**
 * Where to find a column.
 */
export interface ColumnName {
    /**
     * The table that it is in.
     */
    table: string;
    /**
     * What formulas call it.
     */
    column: string;
}

/**
 * Which values belong in a column.
 */
export type Kind = { _tag: "Any" } | { _tag: "Text" } | { _tag: "Numeric" } | { _tag: "Integer" } | { _tag: "Toggle" } | { _tag: "Date" } | { _tag: "DateTime" } | { _tag: "Choice" } | { _tag: "ChoiceList" } | { _tag: "Reference"; table: string } | { _tag: "ReferenceList"; table: string } | { _tag: "Attachments" } | { _tag: "Unknown"; name: string };

/**
 * Why a change is not possible.
 */
export type ChangeError = { _tag: "NoColumn"; column: ColumnName } | { _tag: "NoChoices"; column: ColumnName } | { _tag: "NotOffered"; column: ColumnName; choice: string } | { _tag: "InUse"; column: ColumnName; choice: string; rows: number } | { _tag: "Unreadable"; column: ColumnName };

/**
 * Why a formula cannot work.
 */
export type Fault = { _tag: "Syntax"; line: number; message: string } | { _tag: "NoResult"; line: number } | { _tag: "UnknownColumn"; line: number; table: string; column: string } | { _tag: "UnknownName"; line: number; name: string } | { _tag: "NoRows"; line: number; table: string; column: string } | { _tag: "Assigns"; line: number } | { _tag: "Circular"; through: ColumnName[] } | { _tag: "TooLong" };


/**
 * See `app_core::about`.
 */
export function about(): About;

/**
 * See `app_core::amend`.
 */
export function amend(changes: Change[], change: Change): Change[];

/**
 * See `app_core::Document::apply`. On the desktop, saving a file does this.
 */
export function apply(document: Document, changes: Change[]): DocumentOutcome;

/**
 * See `app_core::compare`.
 */
export function compare(document: Document, changes: Change[], other?: Document | null, tables?: TablePair | null): ComparisonOutcome;

/**
 * See `app_core::review`.
 */
export function review(document: Document, changes: Change[]): ReviewOutcome;

/**
 * Runs once, when the module loads. Panics and logs go to the browser's console.
 */
export function start(): void;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly about: () => [number, number, number];
    readonly amend: (a: number, b: number, c: any) => [number, number, number, number];
    readonly apply: (a: any, b: number, c: number) => [number, number, number];
    readonly compare: (a: any, b: number, c: number, d: number, e: number) => [number, number, number];
    readonly review: (a: any, b: number, c: number) => [number, number, number];
    readonly start: () => void;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __externref_drop_slice: (a: number, b: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
