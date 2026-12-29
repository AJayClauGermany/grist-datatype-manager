<!-- One way in which two columns differ. -->
<script lang="ts">
  import Token from "../choices/Token.svelte";
  import type { Names } from "../document/names.ts";
  import type { Difference, Formula } from "../platform/backend.ts";

  interface Props {
    readonly difference: Difference;
    readonly names: Names;
  }

  const { difference, names }: Props = $props();

  const code = (formula: Formula | null) => formula?.code ?? "No formula";
</script>

<li class="flex flex-wrap items-baseline gap-x-2 gap-y-1 text-sm">
  {#if difference._tag === "Type"}
    <span class="text-muted-foreground w-28 shrink-0">Type</span>
    {names.kind(difference.here)} here, {names.kind(difference.there)} there
  {:else if difference._tag === "Label"}
    <span class="text-muted-foreground w-28 shrink-0">Label</span>
    “{difference.here}” here, “{difference.there}” there
  {:else if difference._tag === "Formula"}
    <span class="text-muted-foreground w-28 shrink-0">Formula</span>
    <span class="min-w-0 flex-1 space-y-1">
      {#each [["Here", difference.here], ["There", difference.there]] as const as [side, formula] (side)}
        <span class="flex gap-2">
          <span class="text-muted-foreground w-10 shrink-0 text-xs leading-6">{side}</span>
          <code class="bg-muted/50 min-w-0 flex-1 rounded px-2 py-1 text-xs whitespace-pre-wrap">
            {code(formula)}
          </code>
        </span>
      {/each}
    </span>
  {:else if difference._tag === "MissingChoice"}
    <span class="text-muted-foreground w-28 shrink-0">Missing here</span>
    <Token choice={difference.choice} colors={difference.colors} />
  {:else if difference._tag === "ExtraChoice"}
    <span class="text-muted-foreground w-28 shrink-0">Only here</span>
    <Token choice={difference.choice} colors={difference.colors} />
  {:else}
    <span class="text-muted-foreground w-28 shrink-0">Other colours</span>
    <Token choice={difference.choice} colors={difference.here} /> here,
    <Token choice={difference.choice} colors={difference.there} /> there
  {/if}
</li>
