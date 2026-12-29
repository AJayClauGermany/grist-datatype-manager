<!-- What someone should know about a column at a glance. -->
<script lang="ts">
  import type { ColumnReview, FormulaReview, Pattern } from "../platform/backend.ts";
  import Badge from "../ui/Badge.svelte";
  import { count } from "../ui/words.ts";

  interface Props {
    readonly column: ColumnReview;
    readonly formula: FormulaReview | undefined;
    /** How many values its choices lack. */
    readonly missing: number;
  }

  const { column, formula, missing }: Props = $props();

  interface Remark {
    readonly tone: "plain" | "warning" | "problem";
    readonly text: string;
    readonly isShown: boolean;
  }

  const suggestions: Record<Pattern, string> = {
    Numbers: "All numbers, so Numeric would fit",
    Dates: "All dates, so Date would fit",
    Repeats: "Few texts that repeat, so Choice would fit",
  };

  const about = ({ runs, faults, weight }: FormulaReview): Remark[] => [
    {
      tone: "plain",
      text: runs === "Always" ? "Formula" : "Formula, on some changes",
      isShown: true,
    },
    { tone: "problem", text: "Cannot work", isShown: faults.length > 0 },
    {
      tone: weight === "Heavy" ? "problem" : "warning",
      text: weight,
      isShown: weight !== "Light",
    },
  ];

  const remarks = $derived<Remark[]>([
    ...(formula ? about(formula) : []),
    { tone: "warning", text: count(missing, "missing choice"), isShown: missing > 0 },
    { tone: "problem", text: count(column.errors, "error"), isShown: column.errors > 0 },
    {
      tone: "warning",
      text: `Not in the other table: ${column.strays.map(({ text }) => text).join(", ")}`,
      isShown: column.strays.length > 0,
    },
    {
      tone: "warning",
      text: `${count(column.misfits, "cell does", "cells do")} not fit the type`,
      isShown: column.strays.length === 0 && column.misfits > 0,
    },
    {
      tone: "plain",
      text: column.suggestion === null ? "" : suggestions[column.suggestion],
      isShown: column.suggestion !== null,
    },
  ]);
</script>

{#each remarks.filter(({ isShown }) => isShown) as { tone, text } (text)}
  <Badge {tone}>{text}</Badge>
{/each}
