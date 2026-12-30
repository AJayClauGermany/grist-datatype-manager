import type { ColumnName, Kind, Review } from "../platform/backend.ts";

const key = ({ table, column }: ColumnName) => JSON.stringify([table, column]);

const KINDS = {
  Any: "Any",
  Text: "Text",
  Numeric: "Numeric",
  Integer: "Integer",
  Toggle: "Toggle",
  Date: "Date",
  DateTime: "Date and time",
  Choice: "Choice",
  ChoiceList: "Choice list",
  Attachments: "Attachments",
};

/** What people call the tables and columns of a document. Formulas use other names. */
export class Names {
  readonly #tables: ReadonlyMap<string, string>;
  readonly #columns: ReadonlyMap<string, string>;

  constructor({ tables, formulas }: Review) {
    this.#tables = new Map(tables.map(({ name, title }) => [name, title]));
    this.#columns = new Map([
      // Style rules are formulas, but not columns that anyone sees.
      ...formulas.map(({ column, label }) => [key(column), label] as const),
      ...tables.flatMap((table) =>
        table.columns.map(
          ({ name, label }) => [key({ table: table.name, column: name }), label] as const,
        ),
      ),
    ]);
  }

  table(name: string) {
    return this.#tables.get(name) ?? name;
  }

  /** Without its table. */
  label(column: ColumnName) {
    return this.#columns.get(key(column)) ?? column.column;
  }

  column(column: ColumnName) {
    return `${this.table(column.table)} · ${this.label(column)}`;
  }

  kind(kind: Kind) {
    if (kind._tag === "Reference") {
      return `→ ${this.table(kind.table)}`;
    }
    if (kind._tag === "ReferenceList") {
      return `→ ${this.table(kind.table)}, several`;
    }
    return kind._tag === "Unknown" ? kind.name : KINDS[kind._tag];
  }
}

/** Finds a column on the page, to scroll to it. */
export const anchor = (section: string, { table, column }: ColumnName) =>
  `${section}-${table}-${column}`;
