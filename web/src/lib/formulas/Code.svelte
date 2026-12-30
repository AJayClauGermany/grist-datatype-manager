<!-- A formula, with numbers if it has several lines. -->
<script lang="ts">
  interface Props {
    readonly code: string;
    /** The lines with a mistake, starting with 1. */
    readonly wrong: readonly number[];
  }

  const { code, wrong }: Props = $props();

  const lines = $derived(code.split("\n"));
</script>

<div class="bg-muted/50 overflow-x-auto rounded-md py-2 font-mono text-xs leading-5">
  <code class="block w-max min-w-full">
    {#each lines as line, index (index)}
      <span
        class={["flex gap-3 px-3 whitespace-pre", wrong.includes(index + 1) && "bg-destructive/10"]}
      >
        {#if lines.length > 1}
          <span class="text-muted-foreground w-5 text-right select-none" aria-hidden="true">
            {index + 1}
          </span>
        {/if}
        <span>{line}</span>
      </span>
    {/each}
  </code>
</div>
