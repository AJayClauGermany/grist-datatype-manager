<!-- What the lines between tables mean. -->
<script lang="ts">
  const kinds = [
    { text: "A column refers to the other table", dashes: undefined },
    { text: "Only a formula reads it", dashes: "4 4" },
  ];
</script>

<p class="text-muted-foreground flex flex-wrap gap-x-6 gap-y-1 text-xs">
  {#each kinds as { text, dashes } (text)}
    <span class="flex items-center gap-2">
      <svg width="28" height="2" aria-hidden="true">
        <path
          d="M 0 1 H 28"
          class="stroke-muted-foreground"
          stroke-width="1.5"
          stroke-dasharray={dashes}
        />
      </svg>
      {text}
    </span>
  {/each}
</p>
