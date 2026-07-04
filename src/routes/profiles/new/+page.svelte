<script lang="ts">
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import AppShell from '$lib/components/AppShell.svelte';
  import CommonButton from '$lib/components/CommonButton.svelte';
  import DirectorySelector from '$lib/components/DirectorySelector.svelte';
  import { Dialog, Portal } from '@skeletonlabs/skeleton-svelte';

  let source = $state('');

  const className =
    'transition transition-discrete opacity-0 starting:data-[state=open]:opacity-0 data-[state=open]:opacity-100';

  let opened = $state(false);
</script>

<AppShell>
  <main class="bg-layer1 w-1/2 h-dvh p-main-container flex flex-col vgap-contents">
    <div class="flex flex-row">
      <button class="btn btn-sm preset-outlined-error-500" onclick={() => goto(resolve('/'))}
        >Cancel (discard changes)</button
      >
    </div>
    <DirectorySelector id="source" label="Source" bind:value={source} />
    <div>
      <label for="destination">Destination</label>
      <div class="flex gap-form-button">
        <input type="text" name="destination" id="destination" class="input" />
        <CommonButton>Select</CommonButton>
      </div>
    </div>
    <hr class="hr" />
    <div class="flex flex-row justify-end hgap-common">
      <CommonButton>Update</CommonButton>
      <!-- <CommonButton>Cancel</CommonButton> -->
    </div>
    <p>
      <CommonButton
        onclick={() => {
          opened = true;
        }}>Open!</CommonButton
      >
    </p>
    <Dialog open={opened} onOpenChange={(e) => (opened = e.open)}>
      <Portal>
        <Dialog.Backdrop class="fixed inset-0 z-50 bg-surface-50-950/60" />
        <Dialog.Positioner class="fixed inset-0 z-50 flex justify-center items-center">
          <Dialog.Content
            class="bg-surface-100-900 min-w-3xs max-w-lg p-4 flex flex-col gap-4 shadow-md {className}"
          >
            <div class="flex flex-col vgap-contents">
              <Dialog.Title class="text-xl font-bold">Error</Dialog.Title>
              <Dialog.Description
                >This is a description! This is a description! This is a description!This is a
                description! This is a description! This is a description!</Dialog.Description
              >
            </div>
            <footer class="flex flex-row justify-end">
              <Dialog.CloseTrigger class="btn preset-outlined-surface-500"
                >Close!</Dialog.CloseTrigger
              >
            </footer>
          </Dialog.Content>
        </Dialog.Positioner>
      </Portal>
    </Dialog>
  </main>
</AppShell>

<style>
</style>
