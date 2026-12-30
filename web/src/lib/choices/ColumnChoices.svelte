<!-- The choices of one column, and what is wrong with them. -->
<script lang="ts">
  import { anchor, type Names } from "../document/names.ts";
  import type { ChoicesReview } from "../platform/backend.ts";
  import { count } from "../ui/words.ts";
  import ChoiceList from "./ChoiceList.svelte";
  import MissingValues from "./MissingValues.svelte";
  import UnusedChoices from "./UnusedChoices.svelte";

  interface Props {
    readonly review: ChoicesReview;
    readonly names: Names;
  }

  const { review, names }: Props = $props();

  const column = $derived(review.column);
  const unused = $derived(review.choices.filter(({ rows }) => rows === 0));
</script>

<article id={anchor("choices", column)} class="bg-card scroll-mt-4 rounded-lg border">
  <header class="flex flex-wrap items-baseline gap-x-3 border-b px-4 py-2.5">
    <h3 class="font-medium">{names.column(column)}</h3>
    <p class="text-muted-foreground text-xs">{count(review.choices.length, "choice")}</p>
  </header>
  {#if review.is_unreadable}
    <p class="px-4 py-3 text-sm">
      The choices are written in a way that this app does not know, so it leaves them alone.
    </p>
  {:else}
    <div class="space-y-5 px-4 py-4">
      <MissingValues {column} missing={review.missing} />
      {#if unused.length > 0}
        <UnusedChoices {column} choices={unused} {names} />
      {/if}
      <ChoiceList {column} choices={review.choices} {names} />
    </div>
  {/if}
</article>
