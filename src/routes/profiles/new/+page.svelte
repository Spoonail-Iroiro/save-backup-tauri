<script lang="ts">
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import AppShell from '$lib/components/AppShell.svelte';
  import CommonButton from '$lib/components/CommonButton.svelte';
  import MessageDialog from '$lib/components/dialog/MessageDialog.svelte';
  import DirectorySelector from '$lib/components/DirectorySelector.svelte';
  import PaneTitle from '$lib/components/PaneTitle.svelte';
  import { isErrorResponse } from '$lib/types/error_response';

  let name = $state('');
  let source = $state('');
  let destination = $state('');
  let restore = $state('');

  let isDialogOpen = $state(false);
  let dialogMessage = $state('');

  function openMessageDialog(message: string) {
    dialogMessage = message;
    isDialogOpen = true;
  }

  function onError(err: unknown) {
    const message = isErrorResponse(err) ? `${err.message}` : `${err}`;
    openMessageDialog(message);
  }
</script>

<AppShell>
  <main class="bg-layer1 w-1/2 h-dvh p-main-container flex flex-col vgap-contents">
    <div class="flex flex-row">
      <button class="btn btn-sm preset-outlined-error-500" onclick={() => goto(resolve('/'))}
        >Cancel (discard changes)</button
      >
    </div>
    <PaneTitle>New Profile</PaneTitle>
    <div>
      <label for="name">Name</label>
      <input type="text" name="name" id="name" autocomplete="off" bind:value={name} class="input" />
    </div>
    <DirectorySelector id="source" label="Source" bind:value={source} {onError} />
    <DirectorySelector id="destination" label="Destination" bind:value={destination} {onError} />
    <DirectorySelector id="restore" label="Restore" bind:value={restore} {onError} />
    <hr class="hr" />
    <div class="flex flex-row justify-end hgap-common">
      <CommonButton>OK</CommonButton>
      <!-- <CommonButton>Cancel</CommonButton> -->
    </div>
    <MessageDialog bind:open={isDialogOpen} title="Error">{dialogMessage}</MessageDialog>
  </main>
</AppShell>

<style>
</style>
