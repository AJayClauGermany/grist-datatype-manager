<script lang="ts">
  interface Props {
    /** "Tables", or "Columns". */
    readonly what: string;
    readonly here: readonly string[];
    readonly there: readonly string[];
  }

  const { what, here, there }: Props = $props();
</script>

{#if here.length > 0}
  <p class="text-sm">{what} only here: {here.join(", ")}</p>
{/if}
{#if there.length > 0}
  <p class="text-sm">{what} only there: {there.join(", ")}</p>
{/if}
