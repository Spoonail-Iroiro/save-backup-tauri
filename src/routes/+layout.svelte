<script lang="ts">
  import ConfirmDialog, {
    getProvider as getConfirmDialogProvider
  } from '$lib/components/dialog/ConfirmDialog.svelte';
  import ErrorDialog, {
    getProvider as getErrorDialogProvider
  } from '$lib/components/dialog/ErrorDialog.svelte';
  import SuccessIcon from '$lib/components/icons/SuccessIcon.svelte';
  import { toaster } from '$lib/singleton/toaster';
  import { Toast } from '@skeletonlabs/skeleton-svelte';
  import { ModeWatcher } from 'mode-watcher';
  import { setConfirmDialogContext, setErrorDialogContext } from './context';
  import './layout.css';

  const { children } = $props();

  let confirmDialogProvider = $state(getConfirmDialogProvider());
  let errorDialogProvider = $state(getErrorDialogProvider());

  setConfirmDialogContext(confirmDialogProvider);
  setErrorDialogContext(errorDialogProvider);
</script>

<ModeWatcher defaultTheme="cerberus" />

{@render children()}

<ConfirmDialog provider={confirmDialogProvider} />
<ErrorDialog provider={errorDialogProvider} />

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
