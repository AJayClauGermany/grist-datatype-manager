import type { Section } from "../document/session.svelte.ts";
import type { ColumnName, Review } from "../platform/backend.ts";
import { count } from "../ui/words.ts";

interface Finding {
  readonly amount: number;
  readonly text: string;
  readonly section: Section;
  readonly isProblem: boolean;
}

const sum = (amounts: readonly number[]) => amounts.reduce((total, amount) => total + amount, 0);

const inChoices = (
  choices: Review["choices"],
  isIgnored: (column: ColumnName, text: string) => boolean,
): Finding[] => {
  const missing = sum(
    choices.map(
      ({ column, missing: values }) => values.filter(({ text }) => !isIgnored(column, text)).length,
    ),
  );
  const unused = sum(choices.map((all) => all.choices.filter(({ rows }) => rows === 0).length));
  const place = { section: "Choices", isProblem: false } as const;
  return [
    {
      ...place,
      amount: missing,
      text: `${count(missing, "value is", "values are")} missing from the choices`,
    },
    { ...place, amount: unused, text: `${count(unused, "choice is", "choices are")} not used` },
  ];
};

const inFormulas = (formulas: Review["formulas"]): Finding[] => {
  const broken = formulas.filter(({ faults }) => faults.length > 0).length;
  const heavy = formulas.filter(({ weight }) => weight === "Heavy").length;
  const failing = formulas.filter(({ faults, errors }) => faults.length === 0 && errors > 0).length;
  const place = { section: "Formulas", isProblem: true } as const;
  return [
    { ...place, amount: broken, text: `${count(broken, "formula")} cannot work` },
    { ...place, amount: heavy, text: `${count(heavy, "formula is", "formulas are")} heavy` },
    { ...place, amount: failing, text: `${count(failing, "more formula")} ended in errors` },
  ];
};

const inTables = (tables: Review["tables"]): Finding[] => {
  const columns = tables.flatMap((table) => table.columns);
  const misfits = columns.filter((column) => column.misfits > 0).length;
  const better = columns.filter(({ suggestion }) => suggestion !== null).length;
  const place = { section: "Overview", isProblem: false } as const;
  return [
    {
      ...place,
      amount: misfits,
      text: `${count(misfits, "column has", "columns have")} cells that do not fit`,
    },
    { ...place, amount: better, text: `${count(better, "column")} could have a better type` },
  ];
};

/** What to look at in a document, in a few words each. What someone ignored does not count. */
export const summarize = (
  { tables, choices, formulas }: Review,
  isIgnored: (column: ColumnName, text: string) => boolean,
) =>
  [...inChoices(choices, isIgnored), ...inFormulas(formulas), ...inTables(tables)].filter(
    ({ amount }) => amount > 0,
  );
