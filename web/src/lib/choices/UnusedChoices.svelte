<!-- Asks whether to remove the choices that no row has. -->
<script lang="ts">
  import type { Names } from "../document/names.ts";
  import { getSession } from "../document/session.svelte.ts";
  import type { ChoiceReview, ColumnName } from "../platform/backend.ts";
  import Button from "../ui/Button.svelte";
  import Token from "./Token.svelte";

  interface Props {
    readonly column: ColumnName;
    readonly choices: readonly ChoiceReview[];
    readonly names: Names;
  }

  const { column, choices, names }: Props = $props();
  const session = getSession();
</script>

<section class="space-y-2" aria-label="Not used">
  <h4 class="text-sm font-medium">
    No row has {choices.length === 1 ? "this choice" : "these choices"}. Remove?
  </h4>
  <ul class="space-y-1.5">
    {#each choices as { choice, colors, mentions } (choice)}
      <li class="flex flex-wrap items-center gap-2" aria-label={choice}>
        <Token {choice} {colors} />
        {#if mentions.length > 0}
          <span class="text-warning text-sm">
            {mentions.map((mention) => names.column(mention)).join(", ")}
            {mentions.length === 1 ? "mentions" : "mention"} it
          </span>
        {/if}
        <Button
          class="ml-auto"
          onclick={() => session.approve([{ _tag: "Remove", column, choice }])}
        >
          Remove
        </Button>
      </li>
    {/each}
  </ul>
</section>
