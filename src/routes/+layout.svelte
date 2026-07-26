<script lang="ts">
  import SuccessIcon from '$lib/components/icons/SuccessIcon.svelte';
  import { toaster } from '$lib/singleton/toaster';
  import { Toast } from '@skeletonlabs/skeleton-svelte';
  import { ModeWatcher } from 'mode-watcher';
  import './layout.css';

  const { children } = $props();
</script>

<ModeWatcher defaultTheme="cerberus" />

{@render children()}

<Toast.Group {toaster}>
  {#snippet children(toast)}
    <Toast
      {toast}
      class="toast-{toast.type ?? 'info'} p-toast max-w-full"
      onclick={() => toaster.dismiss(toast.id)}
    >
      {#if toast.type === 'success'}
        <SuccessIcon />
      {/if}
      <Toast.Message>
        <Toast.Title>{toast.title}</Toast.Title>
        <Toast.Description>{toast.description}</Toast.Description>
      </Toast.Message>
      <Toast.CloseTrigger />
    </Toast>
  {/snippet}
</Toast.Group>
