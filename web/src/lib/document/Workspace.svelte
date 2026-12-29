<!-- An open document. -->
<script lang="ts">
  import Choices from "../choices/Choices.svelte";
  import Compare from "../compare/Compare.svelte";
  import Formulas from "../formulas/Formulas.svelte";
  import Overview from "../overview/Overview.svelte";
  import Button from "../ui/Button.svelte";
  import { count } from "../ui/words.ts";
  import Changes from "./Changes.svelte";
  import { anchor, Names } from "./names.ts";
  import Notice from "./Notice.svelte";
  import { fileName } from "./problems.ts";
  import { type Opened, getSession, type Section } from "./session.svelte.ts";

  interface Props {
    readonly opened: Opened;
  }

  const { opened }: Props = $props();
  const session = getSession();

  const sections: readonly Section[] = ["Overview", "Choices", "Formulas", "Compare"];

  const review = $derived(opened.review);
  const names = $derived(new Names(review));
  const section = $derived(session.place.section);
  let isLeaving = $state(false);

  // Runs once the section is on the page.
  $effect(() => {
    const { section: goal, column } = session.place;
    if (column === undefined) {
      scrollTo({ top: 0 });
    } else {
      const id = CSS.escape(anchor(goal.toLowerCase(), column));
      document.querySelector(`#${id}`)?.scrollIntoView();
    }
  });

  const leave = () => {
    if (opened.changes.length > 0 && !isLeaving) {
      isLeaving = true;
    } else {
      session.close();
    }
  };
</script>

<div class="mx-auto flex min-h-screen max-w-6xl flex-col px-6">
  <header class="flex flex-wrap items-center gap-x-6 gap-y-3 border-b py-4">
    <div class="min-w-0">
      <h1 class="truncate font-semibold">{fileName(opened.path)}</h1>
      <p class="text-muted-foreground text-xs">
        {count(review.tables.length, "table")}, {count(
          review.tables.reduce((sum, { columns }) => sum + columns.length, 0),
          "column",
        )}, {count(review.formulas.length, "formula")}
      </p>
    </div>
    <nav class="flex gap-1" aria-label="Parts">
      {#each sections as name (name)}
        <button
          type="button"
          class={[
            "focus-visible:outline-ring rounded-md px-3 py-1.5 text-sm focus-visible:outline-2",
            section === name
              ? "bg-secondary font-medium"
              : "text-muted-foreground hover:text-foreground",
          ]}
          aria-current={section === name ? "page" : undefined}
          onclick={() => session.show(name)}
        >
          {name}
        </button>
      {/each}
    </nav>
    <div class="ml-auto flex flex-wrap items-center gap-2 text-sm">
      {#if isLeaving && opened.changes.length > 0}
        <span role="alert">Discard {count(opened.changes.length, "change")}?</span>
        <Button onclick={leave}>Discard</Button>
        <Button look="quiet" onclick={() => (isLeaving = false)}>Keep</Button>
      {:else}
        <Button look="quiet" onclick={leave}>Close</Button>
      {/if}
    </div>
  </header>
  <main class="flex-1 space-y-6 py-6">
    <Notice />
    {#if section === "Overview"}
      <Overview {review} {names} />
    {:else if section === "Choices"}
      <Choices {review} {names} />
    {:else if section === "Formulas"}
      <Formulas {review} {names} />
    {:else}
      <Compare {opened} {names} />
    {/if}
  </main>
  {#if opened.changes.length > 0}
    <Changes changes={opened.changes} {names} />
  {/if}
</div>
