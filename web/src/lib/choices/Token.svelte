<!-- A choice, as Grist shows it. -->
<script lang="ts">
  import type { Colors } from "../platform/backend.ts";
  import { shown } from "./contrast.ts";

  interface Props {
    readonly choice: string;
    /** Without them, it is one that the column does not offer. */
    readonly colors?: Colors | undefined;
  }

  const { choice, colors }: Props = $props();

  const style = $derived.by(() => {
    if (colors === undefined) {
      return undefined;
    }
    const { fill, text } = shown(colors);
    return `background-color: ${fill}; color: ${text}`;
  });
</script>

<span
  class={[
    "inline-block max-w-64 truncate rounded-[3px] px-1.5 py-px text-sm",
    colors === undefined && "bg-background text-foreground ring-destructive ring-1 ring-inset",
  ]}
  title={choice}
  {style}
>
  {choice}
</span>
