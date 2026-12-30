<!-- The lines between tables, behind them. -->
<script lang="ts">
  import type { Link } from "../platform/backend.ts";
  import type { Layout } from "./layout.ts";

  interface Props {
    readonly layout: Layout;
    /** The table whose lines stand out. */
    readonly active: string | undefined;
  }

  const { layout, active }: Props = $props();

  const look = ({ from, to }: Link) => {
    if (active === undefined) {
      return "text-muted-foreground";
    }
    return from === active || to === active ? "text-primary" : "text-muted-foreground opacity-20";
  };
</script>

<svg
  class="absolute inset-0"
  width={layout.width}
  height={layout.height}
  fill="none"
  stroke="currentColor"
  stroke-width="1.5"
  aria-hidden="true"
>
  {#each layout.lines as { link, path, arrow } (path)}
    <g class={["transition-opacity", look(link)]}>
      <path d={path} stroke-dasharray={link.references.length > 0 ? undefined : "4 4"} />
      <path d={arrow} fill="currentColor" stroke="none" />
    </g>
  {/each}
</svg>
