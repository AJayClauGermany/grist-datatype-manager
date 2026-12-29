<!-- Asks whether to add the values that a column does not offer. -->
<script lang="ts">
  import { getSession } from "../document/session.svelte.ts";
  import type { Change, ColumnName, Missing } from "../platform/backend.ts";
  import Button from "../ui/Button.svelte";
  import { count } from "../ui/words.ts";
  import MissingValue from "./MissingValue.svelte";

  interface Props {
    readonly column: ColumnName;
    readonly missing: readonly Missing[];
  }

  const { column, missing }: Props = $props();
  const session = getSession();

  const asked = $derived(missing.filter(({ text }) => !session.isIgnored(column, text)));
  const ignored = $derived(missing.filter(({ text }) => session.isIgnored(column, text)));

  const add = ({ text }: Missing): Change => ({
    _tag: "Add",
    column,
    choice: text,
    colors: { fill: null, text: null },
  });
</script>

{#if asked.length > 0}
  <section class="space-y-2" aria-label="Missing">
    <div class="flex flex-wrap items-center gap-3">
      <h4 class="text-warning text-sm font-medium">
        {count(asked.length, "value is", "values are")} not in the list. Add?
      </h4>
      {#if asked.length > 1}
        <Button look="quiet" onclick={() => session.approve(asked.map(add))}>Add all</Button>
      {/if}
    </div>
    <ul class="space-y-1.5">
      {#each asked as one (one.text)}
        <MissingValue missing={one}>
          <Button onclick={() => session.approve([add(one)])}>Add</Button>
          <Button look="quiet" onclick={() => session.ignore(column, one.text)}>Ignore</Button>
        </MissingValue>
      {/each}
    </ul>
  </section>
{/if}
{#if ignored.length > 0}
  <details class="text-sm">
    <summary class="text-muted-foreground cursor-pointer">
      {count(ignored.length, "value")} ignored
    </summary>
    <ul class="mt-2 space-y-1.5" aria-label="Ignored">
      {#each ignored as one (one.text)}
        <MissingValue missing={one}>
          <Button look="quiet" onclick={() => session.restore(column, one.text)}>Ask again</Button>
        </MissingValue>
      {/each}
    </ul>
  </details>
{/if}
