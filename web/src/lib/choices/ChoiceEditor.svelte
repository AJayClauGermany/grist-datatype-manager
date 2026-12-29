<!-- What someone can do with one choice. -->
<script lang="ts">
  import type { Names } from "../document/names.ts";
  import { getSession } from "../document/session.svelte.ts";
  import type { ChoiceReview, Colors, ColumnName } from "../platform/backend.ts";
  import Button from "../ui/Button.svelte";
  import { count } from "../ui/words.ts";
  import ColorPicker from "./ColorPicker.svelte";
  import { shown } from "./contrast.ts";
  import Token from "./Token.svelte";

  interface Props {
    readonly column: ColumnName;
    readonly review: ChoiceReview;
    readonly names: Names;
  }

  const { column, review, names }: Props = $props();
  const session = getSession();

  const { choice, colors, rows, mentions } = $derived(review);
  const paint = (part: Partial<Colors>) =>
    session.approve([{ _tag: "Paint", column, choice, colors: { ...colors, ...part } }]);
</script>

<div role="group" aria-label={choice} class="bg-muted/50 space-y-4 rounded-md border p-4">
  <div class="flex flex-wrap items-center gap-3">
    <Token {choice} {colors} />
    <span class="text-muted-foreground text-sm">
      {rows === 0 ? "Not used" : `In ${count(rows, "row")}`}
    </span>
    {#if rows === 0}
      <Button onclick={() => session.approve([{ _tag: "Remove", column, choice }])}>Remove</Button>
    {/if}
  </div>
  {#if mentions.length > 0}
    <p class="text-sm">
      Formulas that mention it: {mentions.map((mention) => names.column(mention)).join(", ")}
    </p>
  {/if}
  <div class="flex flex-wrap gap-x-10 gap-y-4">
    <ColorPicker
      name="Background"
      value={colors.fill}
      current={shown(colors).fill}
      onpick={(fill) => paint({ fill })}
    />
    <ColorPicker
      name="Text"
      value={colors.text}
      current={shown(colors).text}
      onpick={(text) => paint({ text })}
    />
  </div>
</div>
