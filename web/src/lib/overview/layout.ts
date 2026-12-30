import type { Link } from "../platform/backend.ts";

export const BOX = { width: 168, height: 48 };
const GAP = { x: 88, y: 20 };
// Room for lines that go around a table.
const MARGIN = 24;

interface Point {
  readonly x: number;
  readonly y: number;
}

interface Line {
  readonly link: Link;
  /** For an SVG path. */
  readonly path: string;
  /** The tip of the line, also for a path. */
  readonly arrow: string;
}

export interface Layout {
  readonly width: number;
  readonly height: number;
  /** The upper left corner of each table. */
  readonly boxes: ReadonlyMap<string, Point>;
  readonly lines: readonly Line[];
}

/**
 * How many steps each table is from the left, so that references point to the right. Links that
 * would close a circle do not count, and links that only formulas make are the first to lose.
 */
const rank = (tables: readonly string[], links: readonly Link[]) => {
  const next = new Map<string, string[]>(tables.map((table) => [table, []]));
  const reaches = (from: string, to: string): boolean =>
    from === to || (next.get(from) ?? []).some((through) => reaches(through, to));
  for (const { from, to } of links.toSorted(
    (one, other) => Number(other.references.length > 0) - Number(one.references.length > 0),
  )) {
    if (!reaches(to, from)) {
      next.get(from)?.push(to);
    }
  }

  const ranks = new Map<string, number>(tables.map((table) => [table, 0]));
  const push = (table: string, least: number) => {
    ranks.set(table, Math.max(ranks.get(table) ?? 0, least));
    for (const to of next.get(table) ?? []) {
      push(to, (ranks.get(table) ?? 0) + 1);
    }
  };
  for (const table of tables) {
    push(table, 0);
  }
  return ranks;
};

/** Puts tables next to what they are linked with, which leaves fewer lines that cross. */
const arrange = (columns: readonly string[][], links: readonly Link[]) => {
  const places = new Map<string, number>();
  const settle = (column: readonly string[]) => {
    for (const [place, table] of column.entries()) {
      places.set(table, place - column.length / 2);
    }
  };
  for (const column of columns) {
    settle(column);
  }
  const middle = (table: string) => {
    const near = links
      .filter(({ from, to }) => from === table || to === table)
      .map(({ from, to }) => places.get(from === table ? to : from) ?? 0);
    return near.length === 0
      ? (places.get(table) ?? 0)
      : near.reduce((sum, place) => sum + place, 0) / near.length;
  };
  for (const column of [...columns, ...columns.toReversed()]) {
    column.sort((one, other) => middle(one) - middle(other));
    settle(column);
  }
};

const draw = (from: Point, to: Point) => {
  const isForward = from.x < to.x;
  // Two tables that need each other get two lines, which should not cover each other.
  const height = BOX.height * (isForward ? 0.35 : 0.65);
  const start = { x: from.x + (isForward ? BOX.width : 0), y: from.y + height };
  const end = { x: to.x + (isForward ? 0 : BOX.width), y: to.y + height };
  const sign = isForward ? 1 : -1;
  const isNear = Math.abs(end.x - start.x) <= GAP.x;
  const bend = sign * (isNear ? GAP.x / 2 : GAP.x);
  // Around the tables in between, instead of behind them.
  const detour = isNear ? 0 : -sign * BOX.height;
  const path = `M ${start.x} ${start.y} C ${start.x + bend} ${start.y + detour}, ${end.x - bend} ${end.y + detour}, ${end.x} ${end.y}`;
  return { path, arrow: `M ${end.x} ${end.y} l ${-sign * 9} -5 v 10 z` };
};

/** Where to draw tables, and the links between them. */
export const arrangeTables = (tables: readonly string[], all: readonly Link[]): Layout => {
  const links = all.filter(
    ({ from, to }) => from !== to && tables.includes(from) && tables.includes(to),
  );
  const ranks = rank(tables, links);
  const columns: string[][] = Array.from(
    { length: Math.max(0, ...ranks.values()) + 1 },
    (_, step) => tables.filter((table) => ranks.get(table) === step),
  );
  arrange(columns, links);

  const heightOf = (column: readonly string[]) => column.length * (BOX.height + GAP.y) - GAP.y;
  const height = Math.max(0, ...columns.map((column) => heightOf(column))) + 2 * MARGIN;
  const boxes = new Map(
    columns.flatMap((column, step) =>
      column.map((table, place) => [
        table,
        {
          x: step * (BOX.width + GAP.x),
          y: (height - heightOf(column)) / 2 + place * (BOX.height + GAP.y),
        },
      ]),
    ),
  );
  const lines = links.flatMap((link) => {
    const from = boxes.get(link.from);
    const to = boxes.get(link.to);
    return from === undefined || to === undefined ? [] : [{ link, ...draw(from, to) }];
  });
  return { width: columns.length * (BOX.width + GAP.x) - GAP.x, height, boxes, lines };
};
