import { describe, expect, it } from "@effect/vitest";
import { Schema } from "effect";

import type { Link } from "../platform/backend.ts";
import { arrangeTables, BOX } from "./layout.ts";

const link = (from: string, to: string, isReference = true): Link => ({
  from,
  to,
  references: isReference ? ["A"] : [],
  formulas: isReference ? [] : ["B"],
});

describe("arrangeTables", () => {
  it("puts a table to the left of those that it refers to, even if formulas go back", () => {
    const { boxes } = arrangeTables(
      ["People", "Projects", "Tasks"],
      [link("People", "Tasks", false), link("Projects", "People"), link("Tasks", "Projects")],
    );
    const fromLeft = [...boxes].toSorted(([, one], [, other]) => one.x - other.x);
    expect(fromLeft.map(([table]) => table)).toEqual(["Tasks", "Projects", "People"]);
    expect(new Set(fromLeft.map(([, { x }]) => x)).size).toBe(3);
  });

  const Table = Schema.Literals(["A", "B", "C", "D", "E"]);
  it.prop(
    "shows each table once, without overlaps, for any links",
    { ends: Schema.Array(Schema.Tuple([Table, Table, Schema.Boolean])) },
    ({ ends }) => {
      const tables = Table.literals;
      const { boxes, lines, width, height } = arrangeTables(
        tables,
        ends.map(([from, to, isReference]) => link(from, to, isReference)),
      );
      expect([...boxes.keys()].toSorted()).toEqual([...tables]);
      expect(lines).toHaveLength(ends.filter(([from, to]) => from !== to).length);
      const places = [...boxes.values()];
      for (const [index, one] of places.entries()) {
        expect(one.x + BOX.width <= width && one.y + BOX.height <= height).toBe(true);
        for (const other of places.slice(index + 1)) {
          const isApart =
            Math.abs(one.x - other.x) >= BOX.width || Math.abs(one.y - other.y) >= BOX.height;
          expect(isApart).toBe(true);
        }
      }
    },
  );
});
