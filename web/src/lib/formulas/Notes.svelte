<!-- What is wrong with a formula, and what makes it slow. -->
<script lang="ts">
  import type { Names } from "../document/names.ts";
  import type { FormulaReview } from "../platform/backend.ts";
  import { codeFor, explainFault, explainSlow } from "./words.ts";

  interface Props {
    readonly review: FormulaReview;
    readonly names: Names;
  }

  const { review, names }: Props = $props();

  const slowness = $derived(review.weight === "Light" ? "Could get slow" : "Slow");
  const notes = $derived([
    ...review.faults.map((fault) => ({
      title: "Mistake",
      look: "text-destructive",
      line: "line" in fault ? fault.line : 0,
      text: explainFault(fault, names),
      code: null,
    })),
    ...review.slow.map((slow) => ({
      title: slowness,
      look: "text-warning",
      line: slow.line,
      text: explainSlow(slow),
      code: codeFor(slow),
    })),
  ]);
  // A single line needs no number.
  const place = (line: number) =>
    line > 0 && review.code.includes("\n") ? ` in line ${line}` : "";
</script>

<ul class="space-y-2 text-sm">
  {#each notes as { title, look, line, text, code }, index (index)}
    <li>
      <span class={["font-medium", look]}>{title}{place(line)}:</span>
      {text}
      {#if code !== null}
        <code class="bg-muted/50 mt-1 block overflow-x-auto rounded px-2 py-1 text-xs">{code}</code>
      {/if}
    </li>
  {/each}
</ul>
