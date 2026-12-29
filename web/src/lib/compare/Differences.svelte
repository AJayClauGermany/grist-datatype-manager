<!-- What a comparison found. -->
<script lang="ts">
  import type { Names } from "../document/names.ts";
  import { getSession } from "../document/session.svelte.ts";
  import type { Comparison } from "../platform/backend.ts";
  import Button from "../ui/Button.svelte";
  import OnlyIn from "./OnlyIn.svelte";
  import TableDifferences from "./TableDifferences.svelte";

  interface Props {
    readonly comparison: Comparison;
    readonly names: Names;
  }

  const { comparison, names }: Props = $props();
  const session = getSession();

  const { only_here: here, only_there: there } = $derived(comparison);
  const differing = $derived(
    comparison.tables.filter(
      ({ only_here, only_there, columns }) =>
        only_here.length + only_there.length + columns.length > 0,
    ),
  );
  const changes = $derived(
    comparison.tables.flatMap(({ columns }) => columns.flatMap((column) => column.changes)),
  );
</script>

{#if here.length + there.length + differing.length === 0}
  <p class="text-sm">Both are the same.</p>
{:else}
  <div class="space-y-4">
    {#if changes.length > 0}
      <div class="flex flex-wrap items-center gap-3">
        <Button look="main" onclick={() => session.approve(changes)}>
          Take over all choices and colours
        </Button>
        <span class="text-muted-foreground text-sm">
          Choices that only this document has stay. Types, formulas and labels can only be changed
          in Grist.
        </span>
      </div>
    {/if}
    <OnlyIn what="Tables" {here} {there} />
    {#each differing as table (JSON.stringify(table.tables))}
      <TableDifferences comparison={table} {names} />
    {/each}
  </div>
{/if}
