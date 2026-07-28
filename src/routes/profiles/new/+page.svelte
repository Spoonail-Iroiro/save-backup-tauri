<script module>
  export type CreateProfileState = {
    partialLoadData: PartialLoadData;
  };
</script>

<script lang="ts">
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { page } from '$app/state';
  import AppShell from '$lib/components/AppShell.svelte';
  import ConfirmDialog, {
    getProvider as getConfirmDialogProvider
  } from '$lib/components/dialog/ConfirmDialog.svelte';
  import ErrorDialog, {
    getProvider as getErrorDialogProvider
  } from '$lib/components/dialog/ErrorDialog.svelte';
  import ProfileForm, { type PartialLoadData } from '$lib/components/pages/ProfileForm.svelte';
  import { commands, type ProfileCreateRequest } from '$lib/types/bindings';

  let processing = $state(false);

  let confirmDialogProvider = $state(getConfirmDialogProvider());
  let errorDialogProvider = $state(getErrorDialogProvider());

  let partialLoadData: PartialLoadData | null = $state(null);

  $effect(() => {
    const state = page.state.createProfileState;
    if (state != null) {
      partialLoadData = state.partialLoadData;
    }
  });

  async function onCreate(req: ProfileCreateRequest) {
    processing = true;
    try {
      const checkResponse = await commands.checkCreateRequest(req);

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

      const result = await commands.createProfile(req);
      if (result.status === 'error') {
        errorDialogProvider.openDialog({ desc: result.error.message });
        return;
      }

      goto(resolve('/'));
    } finally {
      processing = false;
    }
  }
</script>

<AppShell>
  <ProfileForm title="New Profile" onSubmit={onCreate} blockSubmit={processing} {partialLoadData} />
  <ErrorDialog provider={errorDialogProvider} />
  <ConfirmDialog provider={confirmDialogProvider} />
</AppShell>
