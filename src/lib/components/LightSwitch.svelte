<script lang="ts">
  import Moon from '@lucide/svelte/icons/moon';
  import Sun from '@lucide/svelte/icons/sun';
  import { mode, setMode } from 'mode-watcher';

  function onclick() {
    if (mode.current === 'light') {
      setMode('dark');
    } else if (mode.current === 'dark') {
      setMode('light');
    }
  }
</script>

<button class="btn-icon preset-outlined-surface-500 btn-icon-lg" {onclick}>
  {#if mode.current === 'light'}
    <Sun />
  {:else}
    <Moon />
  {/if}
</button>
