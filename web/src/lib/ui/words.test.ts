import { expect, it } from "@effect/vitest";

import { count, duration } from "./words.ts";

it("counts one and many", () => {
  expect([0, 1, 1204].map((amount) => count(amount, "row"))).toEqual([
    "0 rows",
    "1 row",
    "1,204 rows",
  ]);
});

it("rounds a time to what an estimate can know", () => {
  expect([0, 7, 43, 463, 8812, 95_000].map((time) => duration(time))).toEqual([
    "under 1 ms",
    "about 7 ms",
    "about 40 ms",
    "about 0.5 s",
    "about 9 s",
    "about 2 minutes",
  ]);
});
