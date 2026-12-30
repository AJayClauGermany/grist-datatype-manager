<!-- How two tables differ. -->
<script lang="ts">
  import type { Names } from "../document/names.ts";
  import { getSession } from "../document/session.svelte.ts";
  import type { TableComparison } from "../platform/backend.ts";
  import Button from "../ui/Button.svelte";
  import DifferenceRow from "./DifferenceRow.svelte";
  import OnlyIn from "./OnlyIn.svelte";

  interface Props {
    readonly comparison: TableComparison;
    readonly names: Names;
  }

  const { comparison, names }: Props = $props();
  const session = getSession();

  const { here, there } = $derived(comparison.tables);
  const title = $derived(
    here === there ? names.table(here) : `${names.table(here)} and ${names.table(there)}`,
  );
</script>

<article class="bg-card rounded-lg border">
  <h3 class="border-b px-4 py-2.5 font-medium">{title}</h3>
  <div class="space-y-5 px-4 py-4">
    <OnlyIn what="Columns" here={comparison.only_here} there={comparison.only_there} />
    {#each comparison.columns as { column, differences, changes } (column.column)}
      <section class="space-y-2" aria-label={names.label(column)}>
        <div class="flex flex-wrap items-center gap-3">
          <h4 class="text-sm font-medium">{names.label(column)}</h4>
          {#if changes.length > 0}
            <Button onclick={() => session.approve(changes)}>Take over choices and colours</Button>
          {/if}
        </div>
        <ul class="space-y-1.5">
          {#each differences as difference, index (index)}
            <DifferenceRow {difference} {names} />
          {/each}
        </ul>
      </section>
    {/each}
  </div>
</article>
