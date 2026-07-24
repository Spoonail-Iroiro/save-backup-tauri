<script lang="ts">
  let { path }: PropType = $props();
  type PropType = {
    path: string;
  };

  let split_path = $derived(path.split('\\'));
</script>

{#each split_path as pe, i (i)}
  {#if i !== 0}
    /<wbr />
  {/if}{pe}
{/each}
