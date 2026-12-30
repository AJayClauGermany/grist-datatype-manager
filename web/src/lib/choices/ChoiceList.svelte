<!-- All choices of a column. Selecting one shows what can be done with it. -->
<script lang="ts">
  import type { Names } from "../document/names.ts";
  import type { ChoiceReview, ColumnName } from "../platform/backend.ts";
  import ChoiceEditor from "./ChoiceEditor.svelte";
  import Token from "./Token.svelte";

  interface Props {
    readonly column: ColumnName;
    readonly choices: readonly ChoiceReview[];
    readonly names: Names;
  }

  const { column, choices, names }: Props = $props();

  let selected = $state<string>();
  const editing = $derived(choices.find(({ choice }) => choice === selected));
</script>

<section class="space-y-3" aria-label="Choices">
  <h4 class="text-sm font-medium">Choices</h4>
  <ul class="flex flex-wrap gap-1.5">
    {#each choices as { choice, colors, rows } (choice)}
      <li>
        <button
          type="button"
          class={[
            "hover:bg-accent focus-visible:outline-ring flex items-center gap-1.5 rounded-md border p-1 pr-2 focus-visible:outline-2",
            selected === choice && "border-primary",
          ]}
          aria-expanded={selected === choice}
          onclick={() => (selected = selected === choice ? undefined : choice)}
        >
          <Token {choice} {colors} />
          <span class="text-muted-foreground text-xs tabular-nums">{rows}</span>
        </button>
      </li>
    {:else}
      <li class="text-muted-foreground text-sm">None yet.</li>
    {/each}
  </ul>
  {#if editing !== undefined}
    <ChoiceEditor {column} review={editing} {names} />
  {/if}
</section>
