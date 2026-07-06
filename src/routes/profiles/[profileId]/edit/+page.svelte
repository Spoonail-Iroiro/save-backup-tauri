<script lang="ts">
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import AppShell from '$lib/components/AppShell.svelte';
  import ConfirmDialogP from '$lib/components/dialog/ConfirmDialogP.svelte';
  import { ConfirmDialogProvider } from '$lib/components/dialog/ConfirmDialogProvider.svelte';
  import MessageDialog from '$lib/components/dialog/MessageDialog.svelte';
  import ProfileForm from '$lib/components/pages/ProfileForm.svelte';
  import { commands, type ProfileCreateRequest } from '$lib/types/bindings';
  import type { PageProps } from './$types';

  let { data }: PageProps = $props();

  let processing = $state(false);

  let isDialogOpen = $state(false);
  let dialogMessage = $state('');

  let confirmDialogProvider = $state(new ConfirmDialogProvider());

  let request = $derived.by(() => {
    const req: ProfileCreateRequest = {
      name: data.profile.name,
      backup_option: data.profile.backup_option,
      source_dir: data.profile.source_dir
    };
    return req;
  });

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

      const result = await commands.updateProfile(data.profileId, request);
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
  {#key data}
    <ProfileForm title="Edit Profile" {onSubmit} blockSubmit={processing} loadData={request} />
  {/key}
  <MessageDialog bind:open={isDialogOpen} title="Error">{dialogMessage}</MessageDialog>
  <ConfirmDialogP provider={confirmDialogProvider} />
</AppShell>
