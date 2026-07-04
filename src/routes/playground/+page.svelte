<script lang="ts">
  import AppShell from '$lib/components/AppShell.svelte';
  import CommonButton from '$lib/components/CommonButton.svelte';
  import ConfirmDialog from '$lib/components/dialog/ConfirmDialog.svelte';
  import MessageDialog from '$lib/components/dialog/MessageDialog.svelte';
  import type { PageProps } from './$types';

  let { data }: PageProps = $props();

  let open = $state(false);
  let title = $state('Dialog');
  const className = 'preset-filled-primary-500';
  let buttons = $state([
    {
      id: 'OK',
      className
    },
    {
      id: 'Close'
    }
  ]);

  let answer = $state('No previous answer');

  let messageOpen = $state(false);
  let messageTitle = 'Message';
</script>

<AppShell>
  <main class="bg-layer1 w-1/2 h-dvh p-main-container flex flex-col vgap-contents">
    <ConfirmDialog {title} bind:open onAnswer={(bt) => (answer = bt)}>Confirm dialog</ConfirmDialog>
    <CommonButton onclick={() => (open = true)}>Open</CommonButton>
    <MessageDialog title={messageTitle} bind:open={messageOpen}>Message dialog</MessageDialog>
    <CommonButton onclick={() => (messageOpen = true)}>Open message</CommonButton>
    <p>{answer}</p>
  </main>
</AppShell>
