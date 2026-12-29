<script lang="ts">
  import Button from "../ui/Button.svelte";
  import { PALETTE } from "./palette.ts";

  interface Props {
    /** What it colours. */
    readonly name: string;
    /** Null is the standard colour. */
    readonly value: string | null;
    /** What is shown now, chosen or not. */
    readonly current: string;
    readonly onpick: (color: string | null) => void;
  }

  const { name, value, current, onpick }: Props = $props();
</script>

<fieldset class="space-y-2">
  <legend class="text-sm font-medium">{name}</legend>
  <div class="grid w-fit grid-flow-col grid-rows-4 gap-1">
    {#each PALETTE.flat() as color (color)}
      <button
        type="button"
        class={[
          "size-5 rounded-sm border",
          "focus-visible:outline-ring focus-visible:outline-2 focus-visible:outline-offset-1",
          value === color && "outline-foreground outline-2 outline-offset-1",
        ]}
        style="background-color: {color}"
        title={color}
        aria-label="{name} {color}"
        aria-pressed={value === color}
        onclick={() => onpick(color)}
      ></button>
    {/each}
  </div>
  <div class="flex items-center gap-2">
    <label class="flex items-center gap-2 text-sm">
      <input
        type="color"
        class="h-7 w-10 cursor-pointer rounded border bg-transparent p-0.5"
        value={current.startsWith("#") ? current.toLowerCase() : "#e8e8e8"}
        onchange={({ currentTarget }) => onpick(currentTarget.value.toUpperCase())}
      />
      Other
    </label>
    <Button look="quiet" disabled={value === null} onclick={() => onpick(null)}>Standard</Button>
  </div>
</fieldset>
