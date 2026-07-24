<script lang="ts">
  import Moon from '@lucide/svelte/icons/moon';
  import Sun from '@lucide/svelte/icons/sun';
  import { mode, setMode } from 'mode-watcher';
  import CommonIconButton from './CommonIconButton.svelte';

  function onclick() {
    if (mode.current === 'light') {
      setMode('dark');
    } else if (mode.current === 'dark') {
      setMode('light');
    }
  }
</script>

<CommonIconButton size="btn-icon-lg" {onclick} title="Switch light/dark mode">
  {#if mode.current === 'light'}
    <Sun />
  {:else}
    <Moon />
  {/if}
</CommonIconButton>
