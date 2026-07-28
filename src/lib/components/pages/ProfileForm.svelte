<script module>
  export type PartialLoadData = {
    name: string;
    source_dir: string;
  };
</script>

<script lang="ts">
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import CommonButton from '$lib/components/CommonButton.svelte';
  import DirectorySelector from '$lib/components/DirectorySelector.svelte';
  import PaneTitle from '$lib/components/PaneTitle.svelte';
  import {
    type BackupNameFormatKind,
    type ErrorResponse,
    type ProfileCreateRequest
  } from '$lib/types/bindings';
  import { onMount } from 'svelte';
  import ErrorDialog, { getProvider } from '../dialog/ErrorDialog.svelte';
  import ScrollablePaneWithTitle from '../ScrollablePaneWithTitle.svelte';

  let {
    title: pageTitle,
    onSubmit,
    loadData = null,
    partialLoadData = null,
    blockSubmit = false
  }: PropType = $props();

  type PropType = {
    title: string;
    onSubmit: (request: ProfileCreateRequest) => void;
    loadData?: ProfileCreateRequest | null;
    partialLoadData?: PartialLoadData | null;
    // Control
    blockSubmit?: boolean;
  };

  const backupNameFormats: BackupNameFormatKind[] = ['WithTimestamp', 'Legacy'];

  let name = $state('');
  let source = $state('');
  let backupRoot = $state('');
  let restore = $state('');
  let backupNameFormat = $state(backupNameFormats[0]);

  let errorDialogProvider = $state(getProvider());
  $effect(() => {
    if (partialLoadData != null) {
      source = partialLoadData.source_dir;
      name = partialLoadData.name;
    }
  });

  onMount(() => {
    if (loadData != null) {
      name = loadData.name;
      source = loadData.source_dir;
      backupRoot = loadData.backup_root;
      restore = loadData.restore_dir;
      backupNameFormat = loadData.backup_name_format;
      // REVISIT: Backup method
    }
  });

  function onError(err: ErrorResponse) {
    errorDialogProvider.openDialog({ desc: err.message });
  }

  function onSubmitLocal() {
    const req: ProfileCreateRequest = {
      name,
      source_dir: source,
      backup_root: backupRoot,
      restore_dir: restore,
      backup_method: { method: 'All' }, // REVISIT: Select backup method
      backup_name_format: backupNameFormat
    };
    onSubmit(req);
  }
</script>

<main class="bg-layer1 flex h-dvh w-1/2 flex-col">
  <div class="p-main-container flex flex-row">
    <CommonButton color="error" size="btn-sm" onclick={() => goto(resolve('/'))}
      >Cancel (discard changes)</CommonButton
    >
    <!-- <button class="btn preset-outlined-error-500 btn-sm" onclick={() => goto(resolve('/'))}
      >Cancel (discard changes)</button
    > -->
  </div>
  <div class="border-b-4 border-double border-surface-500"></div>
  <!-- <div class="border-b border-surface-300-700"></div> -->
  <!-- <hr class="hr" /> -->
  <ScrollablePaneWithTitle class="flex-1">
    {#snippet title()}
      <PaneTitle>{pageTitle}</PaneTitle>
    {/snippet}
    <div class="vgap-contents p-main-container flex flex-col">
      <div>
        <label for="name" class="muted label"
          ><span class="label-text">Name</span>
          <input
            type="text"
            name="name"
            id="name"
            autocomplete="off"
            bind:value={name}
            class="input"
          />
        </label>
      </div>
      <DirectorySelector id="source" label="Source" bind:value={source} {onError} />
      <DirectorySelector id="backup_root" label="Backup Root" bind:value={backupRoot} {onError} />
      <DirectorySelector id="restore" label="Restore" bind:value={restore} {onError} />

      <div class="gap-form-button flex flex-row items-baseline justify-start">
        <label for="nameMethod" class="label w-auto">
          <span class="muted label-text">Name Method</span>
        </label>
        <select id="nameMethod" bind:value={backupNameFormat} class="select w-auto">
          {#each backupNameFormats as method (method)}
            <option value={method}>{method}</option>
          {/each}
        </select>
      </div>
      <hr class="hr" />
      <div class="hgap-common flex flex-row justify-end">
        <CommonButton onclick={onSubmitLocal} disabled={blockSubmit}>OK</CommonButton>
        <!-- <CommonButton>Cancel</CommonButton> -->
      </div>
    </div>
  </ScrollablePaneWithTitle>
  <!-- <MessageDialog bind:open={isDialogOpen}>
    {#snippet title()}
      <ErrorIcon /> Error
    {/snippet}
    {dialogMessage}</MessageDialog
  > -->
  <ErrorDialog provider={errorDialogProvider} />
</main>

<style>
</style>
