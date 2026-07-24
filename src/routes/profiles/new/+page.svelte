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

  let processing = $state(false);

  let confirmDialogProvider = $state(getConfirmDialogProvider());
  let errorDialogProvider = $state(getErrorDialogProvider());

  async function onCreate(req: ProfileCreateRequest) {
    processing = true;
    try {
      const checkResponse = await commands.checkCreateRequest(req);

      if (checkResponse.kind === 'ShowError') {
        errorDialogProvider.openDialogWithDesc(checkResponse.message);
        return;
      }

      if (checkResponse.kind === 'NeedConfirm') {
        const ans = await confirmDialogProvider.openDialogWithDesc(checkResponse.message);
        if (ans === 'Cancel') {
          return;
        }
      }

      const result = await commands.createProfile(req);
      if (result.status === 'error') {
        errorDialogProvider.openDialogWithDesc(result.error.message);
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
  <ErrorDialog provider={errorDialogProvider} />
  <ConfirmDialog provider={confirmDialogProvider} />
</AppShell>
