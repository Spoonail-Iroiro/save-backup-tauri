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
  import ProfileForm, { type PartialLoadData } from '$lib/components/pages/ProfileForm.svelte';
  import { commands, type ProfileCreateRequest } from '$lib/types/bindings';
  import { getConfirmDialogContext, getErrorDialogContext } from '../../context';

  let processing = $state(false);

  let confirmDialogProvider = getConfirmDialogContext();
  let errorDialogProvider = getErrorDialogContext();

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
</AppShell>
