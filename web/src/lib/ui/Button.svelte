<script lang="ts">
  import type { Snippet } from "svelte";
  import type { HTMLButtonAttributes } from "svelte/elements";

  import { cn } from "#lib/utils.ts";

  interface Props extends HTMLButtonAttributes {
    readonly look?: "main" | "normal" | "quiet";
    readonly children: Snippet;
  }

  const { look = "normal", children, class: extra, ...rest }: Props = $props();

  const looks = {
    main: "bg-primary text-primary-foreground hover:bg-primary/90",
    normal: "bg-card hover:bg-accent border",
    quiet: "text-muted-foreground hover:text-foreground hover:bg-accent",
  };
</script>

<button
  type="button"
  class={cn(
    "inline-flex shrink-0 items-center gap-1.5 rounded-md px-2.5 py-1 text-sm font-medium transition-colors",
    "focus-visible:outline-ring focus-visible:outline-2 focus-visible:outline-offset-2",
    "disabled:pointer-events-none disabled:opacity-50",
    looks[look],
    extra,
  )}
  {...rest}
>
  {@render children()}
</button>
