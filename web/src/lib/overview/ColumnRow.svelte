<!-- One column: its name, its type, and what does not fit. -->
<script lang="ts">
  import type { Names } from "../document/names.ts";
  import { getSession } from "../document/session.svelte.ts";
  import type { ColumnName, ColumnReview, Review } from "../platform/backend.ts";
  import Remarks from "./Remarks.svelte";

  interface Props {
    readonly table: string;
    readonly column: ColumnReview;
    readonly review: Review;
    readonly names: Names;
  }

  const { table, column, review, names }: Props = $props();
  const session = getSession();

  const name = $derived({ table, column: column.name });
  const find = <T extends { column: ColumnName }>(all: readonly T[]) =>
    all.find((one) => one.column.table === table && one.column.column === column.name);
  const formula = $derived(find(review.formulas));
  const choices = $derived(find(review.choices));
  const missing = $derived(
    choices?.missing.filter(({ text }) => !session.isIgnored(name, text)).length ?? 0,
  );
</script>

<li class="flex flex-wrap items-baseline gap-x-2 gap-y-1 px-4 py-1.5 text-sm">
  {#if formula || choices}
    <button
      type="button"
      class="decoration-border hover:decoration-primary underline underline-offset-4"
      onclick={() => session.show(formula ? "Formulas" : "Choices", name)}
    >
      {column.label}
    </button>
  {:else}
    <span>{column.label}</span>
  {/if}
  <span class="text-muted-foreground text-xs">{names.kind(column.kind)}</span>
  <Remarks {column} {formula} {missing} />
</li>
