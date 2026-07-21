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
  import type { PageProps } from './$types';

  let { data }: PageProps = $props();

  let processing = $state(false);

  let isDialogOpen = $state(false);
  let dialogMessage = $state('');

  let confirmDialogProvider = $state(new ConfirmDialogProvider());

  function openMessageDialog(message: string) {
    dialogMessage = message;
    isDialogOpen = true;
  }

  async function onSubmit(request: ProfileCreateRequest) {
    processing = true;
    try {
      const checkResponse = await commands.checkCreateRequest(request);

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

      const updateResult = await commands.updateProfile(data.profileId, request);
      if (updateResult.status === 'error') {
        openMessageDialog(updateResult.error.message);
        return;
      }

      const updateLastUsedResult = await commands.updateLastUsed(data.profileId);
      if (updateLastUsedResult.status === 'error') {
        openMessageDialog(updateLastUsedResult.error.message);
        return;
      }

      goto(resolve('/'));
    } finally {
      processing = false;
    }
  }
</script>

<AppShell>
  {#key data}
    <ProfileForm
      title="Edit Profile"
      {onSubmit}
      blockSubmit={processing}
      loadData={data.loadedRequest}
    />
  {/key}
  <MessageDialog bind:open={isDialogOpen}>
    {#snippet title()}
      <ErrorIcon /> Error
    {/snippet}
    {dialogMessage}</MessageDialog
  >
  <ConfirmDialogP provider={confirmDialogProvider} />
</AppShell>
