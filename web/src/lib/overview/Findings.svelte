<script lang="ts">
  import { getSession } from "../document/session.svelte.ts";
  import type { Review } from "../platform/backend.ts";
  import { summarize } from "./findings.ts";

  interface Props {
    readonly review: Review;
  }

  const { review }: Props = $props();
  const session = getSession();

  const findings = $derived(summarize(review, session.isIgnored));
</script>

<ul class="flex flex-wrap gap-2">
  {#each findings as { text, section, isProblem } (text)}
    <li
      class={[
        "rounded-md text-sm",
        isProblem ? "text-destructive bg-destructive/10" : "text-warning bg-warning/10",
      ]}
    >
      {#if section === "Overview"}
        <span class="block px-3 py-1.5">{text}</span>
      {:else}
        <button
          type="button"
          class="focus-visible:outline-ring rounded-md px-3 py-1.5 underline-offset-4 hover:underline focus-visible:outline-2"
          onclick={() => session.show(section)}
        >
          {text}
        </button>
      {/if}
    </li>
  {:else}
    <li class="text-muted-foreground text-sm">Nothing. Everything fits together.</li>
  {/each}
</ul>
