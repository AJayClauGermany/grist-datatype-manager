<script lang="ts">
  import type { Names } from "../document/names.ts";
  import type { Review } from "../platform/backend.ts";
  import Findings from "./Findings.svelte";
  import TableCard from "./TableCard.svelte";
  import TableMap from "./TableMap.svelte";

  interface Props {
    readonly review: Review;
    readonly names: Names;
  }

  const { review, names }: Props = $props();

  const showTable = (name: string) =>
    document.querySelector(`#table-${CSS.escape(name)}`)?.scrollIntoView({ behavior: "smooth" });
</script>

<div class="space-y-10">
  <section class="space-y-3">
    <h2 class="text-lg font-semibold">What to look at</h2>
    <Findings {review} />
  </section>

  <section class="space-y-3">
    <h2 class="text-lg font-semibold">How it fits together</h2>
    <TableMap {review} onshow={showTable} />
  </section>

  <section class="space-y-3">
    <h2 class="text-lg font-semibold">Tables</h2>
    <div class="grid items-start gap-4 lg:grid-cols-2">
      {#each review.tables as table (table.name)}
        <TableCard {table} {review} {names} />
      {/each}
    </div>
  </section>
</div>
