<script lang="ts">
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import AppShell from '$lib/components/AppShell.svelte';
  import ConfirmDialog, {
    getProvider as getConfirmDialogProvider
  } from '$lib/components/dialog/ConfirmDialog.svelte';
  import ErrorDialog, {
    getProvider as getErrorDialogProvider
  } from '$lib/components/dialog/ErrorDialog.svelte';
  import ProfileForm from '$lib/components/pages/ProfileForm.svelte';
  import { commands, type ProfileCreateRequest } from '$lib/types/bindings';
  import type { PageProps } from './$types';

  let { data }: PageProps = $props();

  let processing = $state(false);

  let confirmDialogProvider = $state(getConfirmDialogProvider());
  let errorDialogProvider = $state(getErrorDialogProvider());

  async function onSubmit(request: ProfileCreateRequest) {
    processing = true;
    try {
      const checkResponse = await commands.checkCreateRequest(request);

      if (checkResponse.kind === 'ShowError') {
        errorDialogProvider.openDialog({ desc: checkResponse.message });
        return;
      }

      if (checkResponse.kind === 'NeedConfirm') {
        const ans = await confirmDialogProvider.openDialog({ desc: checkResponse.message });
        if (ans === 'Cancel') {
          return;
        }
      }

      const updateResult = await commands.updateProfile(data.profileId, request);
      if (updateResult.status === 'error') {
        errorDialogProvider.openDialog({ desc: updateResult.error.message });
        return;
      }

      const updateLastUsedResult = await commands.updateLastUsed(data.profileId);
      if (updateLastUsedResult.status === 'error') {
        errorDialogProvider.openDialog({ desc: updateLastUsedResult.error.message });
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
  <ErrorDialog provider={errorDialogProvider} />
  <ConfirmDialog provider={confirmDialogProvider} />
</AppShell>
