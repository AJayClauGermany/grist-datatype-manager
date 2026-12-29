<script lang="ts">
  import type { Names } from "../document/names.ts";
  import type { Review } from "../platform/backend.ts";
  import ColumnChoices from "./ColumnChoices.svelte";

  interface Props {
    readonly review: Review;
    readonly names: Names;
  }

  const { review, names }: Props = $props();
</script>

<section class="space-y-4">
  <h2 class="text-lg font-semibold">Choices</h2>
  {#if review.choices.length === 0}
    <p class="text-muted-foreground text-sm">No column of this document has choices.</p>
  {:else}
    <p class="text-muted-foreground max-w-prose text-sm">
      Select a choice to change its colours. The number says how many rows have it.
    </p>
  {/if}
  {#each review.choices as choices (JSON.stringify(choices.column))}
    <ColumnChoices review={choices} {names} />
  {/each}
</section>
