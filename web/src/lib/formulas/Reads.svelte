<!-- What a formula reads, and how it gets there. -->
<script lang="ts">
  import type { Names } from "../document/names.ts";
  import type { ColumnName, FormulaReview } from "../platform/backend.ts";
  import { REACHES } from "./words.ts";

  interface Props {
    readonly review: FormulaReview;
    readonly names: Names;
  }

  const { review, names }: Props = $props();

  const describe = (column: ColumnName) =>
    column.table === review.column.table ? names.label(column) : names.column(column);
  const groups = $derived(
    REACHES.map(([reach, text]) => ({
      text,
      columns: review.reads
        .filter((read) => read.reach === reach)
        .map(({ column }) => describe(column)),
    })).filter(({ columns }) => columns.length > 0),
  );
</script>

<dl class="text-muted-foreground space-y-0.5 text-xs">
  {#each groups as { text, columns } (text)}
    <div class="flex flex-wrap gap-x-2">
      <dt>{text}:</dt>
      <dd class="text-foreground">{columns.join(", ")}</dd>
    </div>
  {/each}
</dl>
