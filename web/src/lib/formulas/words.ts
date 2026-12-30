import type { Names } from "../document/names.ts";
import type { Fault, Reach, Slow } from "../platform/backend.ts";
import { count } from "../ui/words.ts";

/** How a formula gets to a column, from what costs least to what costs most. */
export const REACHES = [
  ["Row", "In the same row"],
  ["Reference", "Through a reference"],
  ["Lookup", "By a lookup"],
  ["Table", "From every row"],
] as const satisfies [Reach, string][];

/** Why a formula cannot work. */
export const explainFault = (fault: Fault, names: Names) => {
  switch (fault._tag) {
    case "Syntax": {
      return `This is not valid Python: ${fault.message}`;
    }
    case "NoResult": {
      return "It has no result. The last line should be a value, or return one.";
    }
    case "UnknownColumn": {
      return `${names.table(fault.table)} has no column ${fault.column}.`;
    }
    case "UnknownName": {
      return `There is no table, function or variable called ${fault.name}.`;
    }
    case "NoRows": {
      return `${fault.table}.${fault.column} asks the whole table for a value, but only its rows have one. Look up a row first.`;
    }
    case "Assigns": {
      return "It assigns to a column, which formulas cannot do. To compare, use ==.";
    }
    case "Circular": {
      const through = fault.through.map((column) => names.column(column)).join(" → ");
      return `It needs its own result: ${through}.`;
    }
    case "TooLong": {
      return "It is too long for this app to read.";
    }
  }
};

const FUNCTIONS: Record<string, string> = {
  DATEVALUE:
    "DATEVALUE guesses the format of each date. Make the other column a Date, so that nothing has to be guessed.",
};

/** What takes time in a formula, and what would take less. */
export const explainSlow = (slow: Slow) => {
  switch (slow._tag) {
    case "WholeTable": {
      const what = `For each row, it goes through ${count(slow.rows, "row")} of ${slow.table}, and any change there calculates everything again.`;
      return slow.lookup === null ? what : `${what} This finds the same rows directly:`;
    }
    case "LookupInLoop": {
      return `It looks something up in ${slow.table} inside of a loop, about ${count(slow.times, "time")} for each row. Look it up once before the loop.`;
    }
    case "RepeatedLookup": {
      return "It looks up the same thing again. Keep the first result in a variable:";
    }
    case "Waits": {
      return "Each row waits for the result of another one, so one change can calculate many rows again.";
    }
    case "Clock": {
      return "It depends on the time, so Grist calculates it again and again, even if nothing changed.";
    }
    case "Network": {
      return "It asks a server, and waits for the answer.";
    }
    case "WholeRecord": {
      return "It reads every column of a row, so a change to any of them calculates it again.";
    }
    case "Function": {
      return FUNCTIONS[slow.name] ?? `${slow.name} sorts and searches the table for each row.`;
    }
  }
};

/** Code that belongs to the explanation. */
export const codeFor = (slow: Slow) =>
  slow._tag === "WholeTable" || slow._tag === "RepeatedLookup" ? slow.lookup : null;
