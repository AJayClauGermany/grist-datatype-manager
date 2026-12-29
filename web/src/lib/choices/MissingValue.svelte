<!-- A value that rows have, but the column does not offer. -->
<script lang="ts">
  import type { Snippet } from "svelte";

  import type { Missing } from "../platform/backend.ts";
  import { count } from "../ui/words.ts";
  import Token from "./Token.svelte";

  interface Props {
    readonly missing: Missing;
    /** The buttons. */
    readonly children: Snippet;
  }

  const { missing, children }: Props = $props();

  const where = $derived(
    missing.pages.length > 0 ? `, missing only on the page ${missing.pages.join(", ")}` : "",
  );
</script>

<li class="flex flex-wrap items-center gap-2" aria-label={missing.text}>
  <Token choice={missing.text} />
  <span class="text-muted-foreground text-sm">In {count(missing.rows, "row")}{where}</span>
  <span class="ml-auto flex gap-1">{@render children()}</span>
</li>
