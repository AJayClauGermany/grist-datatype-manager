<script lang="ts">
  import { onMount } from "svelte";

  import { Backend } from "#lib/platform/backend.ts";
  import { getRuntime } from "#lib/runtime.ts";

  const runtime = getRuntime();

  let version = $state("");

  onMount(async () => {
    ({ version } = await runtime.runPromise(Backend.use((backend) => backend.about)));
  });
</script>

<main class="mx-auto max-w-2xl p-8">
  <h1 class="mb-6 text-3xl font-semibold tracking-tight">Grist Datatype Manager</h1>
  {#if version !== ""}
    <p class="text-muted-foreground mt-6 text-sm">Version {version}</p>
  {/if}
</main>
