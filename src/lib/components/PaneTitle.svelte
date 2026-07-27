<script lang="ts">
  import type { Snippet } from 'svelte';

  let { class: className, children }: PropType = $props();

  type PropType = {
    class?: string;
    children: Snippet;
  };
</script>

<h2 class="h5 {className}">{@render children()}</h2>
