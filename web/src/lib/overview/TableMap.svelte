<!-- Which tables refer to which. The list of tables below says the same in words. -->
<script lang="ts">
  import type { Review, TableReview } from "../platform/backend.ts";
  import { count } from "../ui/words.ts";
  import { arrangeTables, BOX } from "./layout.ts";
  import Legend from "./Legend.svelte";
  import LinkLines from "./LinkLines.svelte";

  interface Props {
    readonly review: Review;
    readonly onshow: (table: string) => void;
  }

  const { review, onshow }: Props = $props();

  // Summary tables belong to the table that they summarize.
  const own = $derived(review.tables.filter(({ summarizes }) => summarizes === null));
  const linked = $derived(
    new Set(
      review.links.filter(({ from, to }) => from !== to).flatMap(({ from, to }) => [from, to]),
    ),
  );
  const layout = $derived(
    arrangeTables(
      own.map(({ name }) => name).filter((name) => linked.has(name)),
      review.links,
    ),
  );
  const alone = $derived(own.filter(({ name }) => !linked.has(name)));

  let active = $state<string>();

  const position = (name: string) => {
    const { x, y } = layout.boxes.get(name) ?? { x: 0, y: 0 };
    return `position: absolute; left: ${x}px; top: ${y}px`;
  };
</script>

{#snippet box({ name, title, rows }: TableReview, style: string)}
  <button
    type="button"
    class="bg-card hover:border-primary focus-visible:outline-ring flex flex-col justify-center rounded-md border px-3 text-left focus-visible:outline-2"
    style="width: {BOX.width}px; height: {BOX.height}px; {style}"
    onclick={() => onshow(name)}
    onpointerenter={() => (active = name)}
    onpointerleave={() => (active = undefined)}
    onfocus={() => (active = name)}
    onblur={() => (active = undefined)}
  >
    <span class="w-full truncate text-sm font-medium">{title}</span>
    <span class="text-muted-foreground text-xs">{count(rows, "row")}</span>
  </button>
{/snippet}

<div class="space-y-4">
  {#if layout.boxes.size > 0}
    <!-- The space around it leaves room for outlines. -->
    <div class="overflow-x-auto p-1">
      <div class="relative" style="width: {layout.width}px; height: {layout.height}px">
        <LinkLines {layout} {active} />
        {#each own.filter(({ name }) => layout.boxes.has(name)) as table (table.name)}
          {@render box(table, position(table.name))}
        {/each}
      </div>
    </div>
    <Legend />
  {/if}
  {#if alone.length > 0}
    <div class="space-y-2">
      <p class="text-muted-foreground text-xs">Not connected to other tables</p>
      <div class="flex flex-wrap gap-3">
        {#each alone as table (table.name)}
          {@render box(table, "")}
        {/each}
      </div>
    </div>
  {/if}
</div>
