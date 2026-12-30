<!-- One formula: how heavy it is, whether it works, and why. -->
<script lang="ts">
  import { anchor, type Names } from "../document/names.ts";
  import type { FormulaReview, Weight } from "../platform/backend.ts";
  import Badge from "../ui/Badge.svelte";
  import { count, duration } from "../ui/words.ts";
  import Code from "./Code.svelte";
  import Notes from "./Notes.svelte";
  import Reads from "./Reads.svelte";

  interface Props {
    readonly review: FormulaReview;
    readonly names: Names;
  }

  const { review, names }: Props = $props();

  const tones: Record<Weight, "plain" | "warning" | "problem"> = {
    Light: "plain",
    Moderate: "warning",
    Heavy: "problem",
  };

  const wrong = $derived(review.faults.flatMap((fault) => ("line" in fault ? [fault.line] : [])));
</script>

<article id={anchor("formulas", review.column)} class="bg-card scroll-mt-4 rounded-lg border">
  <header class="flex flex-wrap items-baseline gap-x-3 gap-y-1 border-b px-4 py-2.5">
    <h3 class="font-medium">{names.column(review.column)}</h3>
    <Badge tone={tones[review.weight]}>{review.weight}</Badge>
    <span class="text-muted-foreground text-xs">
      {duration(review.milliseconds)} for all rows{review.runs === "Always"
        ? ""
        : ", but only on some changes"}
    </span>
    {#if review.faults.length > 0}
      <Badge tone="problem">Cannot work</Badge>
    {/if}
    {#if review.errors > 0}
      <Badge tone="problem">{count(review.errors, "row")} with an error</Badge>
    {/if}
  </header>
  <div class="space-y-3 px-4 py-3">
    <Code code={review.code} {wrong} />
    <Notes {review} {names} />
    <Reads {review} {names} />
  </div>
</article>
