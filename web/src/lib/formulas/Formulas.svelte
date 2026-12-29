<script lang="ts">
  import type { Names } from "../document/names.ts";
  import type { FormulaReview, Review } from "../platform/backend.ts";
  import FormulaCard from "./FormulaCard.svelte";

  interface Props {
    readonly review: Review;
    readonly names: Names;
  }

  const { review, names }: Props = $props();

  const filters: Record<string, (formula: FormulaReview) => boolean> = {
    All: () => true,
    "With mistakes": ({ faults, errors }) => faults.length > 0 || errors > 0,
    "Could be slow": ({ slow, weight }) => slow.length > 0 || weight !== "Light",
    "Other tables": ({ column, reads }) =>
      reads.some((read) => read.reach !== "Row" || read.column.table !== column.table),
  };

  let filter = $state("All");
  const formulas = $derived(review.formulas.filter(filters[filter] ?? (() => true)));
</script>

<section class="space-y-4">
  <h2 class="text-lg font-semibold">Formulas</h2>
  {#if review.formulas.length === 0}
    <p class="text-muted-foreground text-sm">No column of this document has a formula.</p>
  {:else}
    <p class="text-muted-foreground max-w-prose text-sm">
      Heaviest first. The times are estimates from reading the code, and nothing was run. The
      formula timer in Grist, below its document settings, measures real ones.
    </p>
    <div class="flex flex-wrap gap-1" role="group" aria-label="Show">
      {#each Object.entries(filters) as [name, matches] (name)}
        <button
          type="button"
          class={[
            "focus-visible:outline-ring rounded-md px-2.5 py-1 text-sm focus-visible:outline-2",
            filter === name
              ? "bg-secondary font-medium"
              : "text-muted-foreground hover:text-foreground",
          ]}
          aria-pressed={filter === name}
          onclick={() => (filter = name)}
        >
          {name}
          <span class="text-muted-foreground tabular-nums">
            {review.formulas.filter(matches).length}
          </span>
        </button>
      {/each}
    </div>
  {/if}
  {#each formulas as formula (JSON.stringify(formula.column))}
    <FormulaCard review={formula} {names} />
  {/each}
</section>
