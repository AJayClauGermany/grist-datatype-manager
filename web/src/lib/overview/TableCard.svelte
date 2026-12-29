<!-- One table, its columns, and the tables that it needs. -->
<script lang="ts">
  import type { Names } from "../document/names.ts";
  import type { Link, Review, TableReview } from "../platform/backend.ts";
  import { count } from "../ui/words.ts";
  import ColumnRow from "./ColumnRow.svelte";

  interface Props {
    readonly table: TableReview;
    readonly review: Review;
    readonly names: Names;
  }

  const { table, review, names }: Props = $props();

  const links = $derived(
    review.links.filter(({ from, to }) => from === table.name && to !== table.name),
  );
  const list = ({ from, references, formulas }: Link) =>
    [...references, ...formulas].map((column) => names.label({ table: from, column })).join(", ");
</script>

<article id="table-{table.name}" class="bg-card scroll-mt-4 rounded-lg border">
  <header class="flex flex-wrap items-baseline gap-x-3 border-b px-4 py-2.5">
    <h3 class="font-medium">{table.title}</h3>
    <p class="text-muted-foreground text-xs">
      {count(table.rows, "row")}, {count(table.columns.length, "column")}
      {#if table.summarizes !== null}
        · Summary of {names.table(table.summarizes)}
      {/if}
    </p>
  </header>
  <ul class="divide-y">
    {#each table.columns as column (column.name)}
      <ColumnRow table={table.name} {column} {review} {names} />
    {/each}
  </ul>
  {#each links as link (link.to)}
    <p class="text-muted-foreground border-t px-4 py-2 text-xs">
      Needs {names.table(link.to)}: {list(link)}
    </p>
  {/each}
</article>
