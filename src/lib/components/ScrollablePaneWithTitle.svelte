<script lang="ts">
  /**
   * Scrollable pane with a title fixed at the top
   *
   * Height must be fixed (e.g. dvh, w-full or flex-1 with the paret fixed height) to make the scroll work properly
   */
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
