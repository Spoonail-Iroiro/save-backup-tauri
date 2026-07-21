<script lang="ts">
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import AppShell from '$lib/components/AppShell.svelte';
  import ConfirmDialogP from '$lib/components/dialog/ConfirmDialogP.svelte';
  import { ConfirmDialogProvider } from '$lib/components/dialog/ConfirmDialogProvider.svelte';
  import MessageDialog from '$lib/components/dialog/MessageDialog.svelte';
  import ErrorIcon from '$lib/components/icons/ErrorIcon.svelte';
  import ProfileForm from '$lib/components/pages/ProfileForm.svelte';
  import { commands, type ProfileCreateRequest } from '$lib/types/bindings';

  let processing = $state(false);

  let confirmDialogProvider = $state(new ConfirmDialogProvider());

  let isDialogOpen = $state(false);
  let dialogMessage = $state('');

  function openMessageDialog(message: string) {
    dialogMessage = message;
    isDialogOpen = true;
  }

  async function onCreate(req: ProfileCreateRequest) {
    processing = true;
    try {
      const checkResponse = await commands.checkCreateRequest(req);

      if (checkResponse.kind === 'ShowError') {
        openMessageDialog(checkResponse.message);
        return;
      }

      if (checkResponse.kind === 'NeedConfirm') {
        const ans = await confirmDialogProvider.openConfirmDialog('Confirm', checkResponse.message);
        if (ans === 'Cancel') {
          return;
        }
      }

      const result = await commands.createProfile(req);
      if (result.status === 'error') {
        openMessageDialog(result.error.message);
        return;
      }

      goto(resolve('/'));
    } finally {
      processing = false;
    }
  }
</script>

<AppShell>
  <ProfileForm title="New Profile" onSubmit={onCreate} blockSubmit={processing} />
  <MessageDialog bind:open={isDialogOpen}>
    {#snippet title()}
      <ErrorIcon /> Error
    {/snippet}
    {dialogMessage}</MessageDialog
  >
  <ConfirmDialogP provider={confirmDialogProvider} />
</AppShell>
