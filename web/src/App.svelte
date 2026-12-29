<script lang="ts">
  import { onMount } from "svelte";

  import { Session, setSession } from "#lib/document/session.svelte.ts";
  import Start from "#lib/document/Start.svelte";
  import Workspace from "#lib/document/Workspace.svelte";
  import { Backend } from "#lib/platform/backend.ts";
  import { getRuntime } from "#lib/runtime.ts";

  const runtime = getRuntime();
  const session = setSession(new Session(runtime));

  let version = $state("");

  onMount(async () => {
    ({ version } = await runtime.runPromise(Backend.use((backend) => backend.about)));
  });
</script>

{#if session.opened === undefined}
  <Start {version} />
{:else}
  <Workspace opened={session.opened} />
{/if}
