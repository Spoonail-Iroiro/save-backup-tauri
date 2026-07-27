<script lang="ts">
  import CommonIconButton from '$lib/components/CommonIconButton.svelte';
  import WrenchIcon from '@lucide/svelte/icons/wrench';
  import WrenchOffIcon from '@lucide/svelte/icons/wrench-off';
  import hideDev from './hide-dev.svelte';
</script>

<CommonIconButton
  size="btn-icon-lg"
  onclick={() => (hideDev.hideDev = !hideDev.hideDev)}
  title="Hide/display dev contents"
>
  {#if hideDev.hideDev}
    <WrenchOffIcon />
  {:else}
    <WrenchIcon />
  {/if}
</CommonIconButton>
