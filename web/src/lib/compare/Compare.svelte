<script lang="ts">
  import type { Names } from "../document/names.ts";
  import { fileName } from "../document/problems.ts";
  import { type Opened, getSession } from "../document/session.svelte.ts";
  import type { TablePair } from "../platform/backend.ts";
  import Button from "../ui/Button.svelte";
  import Differences from "./Differences.svelte";

  interface Props {
    readonly opened: Opened;
    readonly names: Names;
  }

  const { opened, names }: Props = $props();
  const session = getSession();

  const other = $derived(session.other);
  const here = $derived(opened.document.tables);
  const there = $derived(other?._tag === "File" ? other.document.tables : here);

  // What someone selected. Empty means every table of the same name.
  let chosen = $state.raw<TablePair>({ here: "", there: "" });
  const pair = $derived(chosen.here === "" || chosen.there === "" ? null : chosen);
  const comparison = $derived(
    other === undefined || (other._tag === "Itself" && pair === null)
      ? undefined
      : session.compare(pair),
  );
</script>

{#snippet select(label: string, side: keyof TablePair, tables: typeof here)}
  <label class="flex items-center gap-2 text-sm">
    <span class="text-muted-foreground">{label}</span>
    <select
      class="bg-card focus-visible:outline-ring rounded-md border px-2 py-1 focus-visible:outline-2"
      value={chosen[side]}
      onchange={({ currentTarget }) => (chosen = { ...chosen, [side]: currentTarget.value })}
    >
      <option value="">{other?._tag === "File" ? "All of the same name" : "Choose a table"}</option>
      {#each tables as { name, title } (name)}
        <option value={name}>{title}</option>
      {/each}
    </select>
  </label>
{/snippet}

<section class="space-y-5">
  <h2 class="text-lg font-semibold">Compare</h2>
  <p class="text-muted-foreground max-w-prose text-sm">
    See how this document differs from another one, such as its template or a copy, or how two of
    its tables differ. Only this document can change.
  </p>
  <div class="flex flex-wrap items-center gap-2">
    <Button onclick={session.chooseOther}>With another document…</Button>
    <Button
      onclick={() => {
        session.other = { _tag: "Itself" };
      }}
    >
      Two tables of this document
    </Button>
  </div>
  {#if other !== undefined}
    <div class="flex flex-wrap items-center gap-x-5 gap-y-2">
      <p class="text-sm font-medium">
        {other._tag === "File" ? `With ${fileName(other.path)}` : "Two tables"}
      </p>
      {@render select("Table here", "here", here)}
      {@render select("Table there", "there", there)}
    </div>
    {#await comparison then found}
      {#if found !== undefined}
        <Differences comparison={found} {names} />
      {/if}
    {/await}
  {/if}
</section>
