<!-- What to see without an open document. -->
<script lang="ts">
  import { onMount } from "svelte";

  import Button from "../ui/Button.svelte";
  import Notice from "./Notice.svelte";
  import { fileName } from "./problems.ts";
  import { getSession } from "./session.svelte.ts";

  interface Props {
    readonly version: string;
  }

  const { version }: Props = $props();
  const session = getSession();

  onMount(session.start);

  const folder = (path: string) => path.slice(0, -fileName(path).length);
</script>

<main class="mx-auto flex min-h-screen max-w-xl flex-col gap-8 px-6 py-16">
  <header class="space-y-3">
    <h1 class="text-2xl font-semibold tracking-tight">Grist Datatype Manager</h1>
    <p class="text-muted-foreground">
      See how a Grist document fits together, which formulas are slow or broken, and which names are
      missing from its choices. Your rows and formulas are never changed.
    </p>
  </header>
  <Notice />
  <div>
    <Button look="main" class="px-4 py-2" disabled={session.isBusy} onclick={() => session.open()}>
      Open a document…
    </Button>
  </div>
  {#if session.recent.length > 0}
    <section class="space-y-2">
      <h2 class="text-sm font-medium">Opened before</h2>
      <ul class="divide-y rounded-lg border">
        {#each session.recent as path (path)}
          <li>
            <button
              type="button"
              class="hover:bg-accent focus-visible:outline-ring flex w-full flex-col px-4 py-2.5 text-left focus-visible:outline-2"
              disabled={session.isBusy}
              onclick={() => session.open(path)}
            >
              <span class="text-sm font-medium">{fileName(path)}</span>
              {#if folder(path) !== ""}
                <span class="text-muted-foreground w-full truncate text-xs">{folder(path)}</span>
              {/if}
            </button>
          </li>
        {/each}
      </ul>
    </section>
  {/if}
  {#if version !== ""}
    <p class="text-muted-foreground mt-auto text-xs">Version {version}</p>
  {/if}
</main>
