<!-- A short remark. Its words say what it means, and the colour only how much it matters. -->
<script lang="ts">
  import type { Snippet } from "svelte";

  interface Props {
    readonly tone?: "plain" | "warning" | "problem";
    readonly children: Snippet;
  }

  const { tone = "plain", children }: Props = $props();

  const tones = {
    plain: "bg-muted text-muted-foreground",
    warning: "bg-warning/10 text-warning",
    problem: "bg-destructive/10 text-destructive",
  };
</script>

<span class={["rounded px-1.5 py-0.5 text-xs font-medium whitespace-nowrap", tones[tone]]}>
  {@render children()}
</span>
