import { DatabaseSync } from "node:sqlite";

/** Every cell of a file, by table, row and column. */
function readCells(file: string) {
  const database = new DatabaseSync(file, { readOnly: true });
  try {
    const cells = new Map<string, string>();
    for (const { name } of database
      .prepare("SELECT name FROM sqlite_schema WHERE type = 'table'")
      .all()) {
      const table = String(name);
      const rows = database.prepare(`SELECT rowid AS "row", * FROM "${table}"`).all();
      for (const row of rows) {
        for (const [column, value] of Object.entries(row)) {
          cells.set(`${table} ${String(row["row"])} ${column}`, JSON.stringify(value));
        }
      }
    }
    return cells;
  } finally {
    database.close();
  }
}

/** Which cells of two files differ, or are only in one of them. */
export function findDifferences(one: string, other: string): string[] {
  const [before, after] = [readCells(one), readCells(other)];
  return [...new Set([...before.keys(), ...after.keys()])].filter(
    (cell) => before.get(cell) !== after.get(cell),
  );
}
