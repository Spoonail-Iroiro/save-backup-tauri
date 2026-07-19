<script lang="ts">
  import type { Snippet } from 'svelte';

  let { title, class: className, children }: PropType = $props();

  type PropType = {
    title: Snippet;
    class?: string | null;
    children: Snippet;
  };
</script>

<div class={['flex', 'flex-col', className]}>
  <header class="p-main-container border-b border-surface-500">
    {@render title()}
  </header>
  <div class="flex-1 overflow-y-auto">
    {@render children()}
  </div>
</div>
