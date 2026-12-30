<!-- What someone approved, and how to write it to the file. -->
<script lang="ts">
  import Token from "../choices/Token.svelte";
  import type { Change } from "../platform/backend.ts";
  import Button from "../ui/Button.svelte";
  import { count } from "../ui/words.ts";
  import type { Names } from "./names.ts";
  import { getSession } from "./session.svelte.ts";

  interface Props {
    readonly changes: readonly Change[];
    readonly names: Names;
  }

  const { changes, names }: Props = $props();
  const session = getSession();

  const verbs: Record<Change["_tag"], string> = {
    Add: "Add",
    Remove: "Remove",
    Paint: "New colours for",
  };
</script>

<section
  aria-label="Changes"
  class="bg-card sticky bottom-0 -mx-6 border-t px-6 py-3 shadow-[0_-4px_12px_rgb(0_0_0/0.06)]"
>
  <div class="flex flex-wrap items-start gap-x-4 gap-y-2">
    <details class="min-w-0 flex-1">
      <summary class="cursor-pointer py-1 text-sm font-medium">
        {count(changes.length, "change")} not saved yet
      </summary>
      <ul class="mt-2 max-h-48 space-y-1 overflow-y-auto">
        {#each changes as change (JSON.stringify([change.column, change.choice]))}
          <li class="flex flex-wrap items-center gap-2 text-sm">
            {verbs[change._tag]}
            <Token
              choice={change.choice}
              colors={"colors" in change ? change.colors : { fill: null, text: null }}
            />
            <span class="text-muted-foreground">{names.column(change.column)}</span>
            <Button look="quiet" class="ml-auto" onclick={() => session.undo(change)}>Undo</Button>
          </li>
        {/each}
      </ul>
    </details>
    <p class="text-muted-foreground max-w-xs text-xs">
      Close the document in Grist first. A copy without the changes is kept next to it.
    </p>
    <Button look="main" disabled={session.isBusy} onclick={session.save}>Save</Button>
  </div>
</section>
