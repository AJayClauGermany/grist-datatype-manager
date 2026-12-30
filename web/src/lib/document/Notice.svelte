<script lang="ts">
  import { getSession } from "./session.svelte.ts";

  const session = getSession();
</script>

{#if session.notice?._tag === "Problem"}
  <p role="alert" class="bg-destructive/10 text-destructive rounded-md px-4 py-3 text-sm">
    {session.notice.text}
  </p>
{:else if session.notice?._tag === "Saved"}
  <p role="status" class="bg-primary/10 rounded-md px-4 py-3 text-sm">
    Saved. You can open the document in Grist again. The copy without the changes is “{session
      .notice.backup}”.
  </p>
{/if}
