<script lang="ts">
  import AppShell from '$lib/components/AppShell.svelte';
  import CommonButton from '$lib/components/CommonButton.svelte';
  import AwaitableDialog from '$lib/components/dialog/AwaitableDialog.svelte';
  import { AwaitableDialogProvider } from '$lib/components/dialog/AwaitableDialogProvider.svelte';
  import ConfirmDialog, {
    getProvider as getConfirmProvider
  } from '$lib/components/dialog/ConfirmDialog.svelte';
  import { type ButtonSpec } from '$lib/components/dialog/DialogBase.svelte';
  import PaneTitle from '$lib/components/PaneTitle.svelte';
  import ScrollablePaneWithTitle from '$lib/components/ScrollablePaneWithTitle.svelte';
  import { getBackups } from '$lib/mock/mock-data';
  import { commands } from '$lib/types/bindings';

  type ButtonType = 'OK' | 'Cancel';

  let answer: ButtonType = $state('Cancel');

  let provider = $state(new AwaitableDialogProvider<ButtonType>());

  let buttons: ButtonSpec<ButtonType>[] = [
    {
      id: 'OK'
    },
    {
      id: 'Cancel',
      isDefault: true
    }
  ];

  let confirmProviderDefaultTitle = $state(getConfirmProvider());
  let confirmProviderCustomTitle = $state(getConfirmProvider());
  let confirmProviderCustomContent = $state(getConfirmProvider());

  let contentLayout = $state('default');

  async function onOpenDialogClick() {
    answer = await provider.openDialog('title', 'description');
  }

  async function onTestError() {
    const result = await commands.errorCmdSample();
    console.log(result);
  }
</script>

<AppShell>
  {#if contentLayout === 'default'}
    <main class="bg-layer1 p-main-container vgap-contents flex h-dvh w-1/2 flex-col">
      <AwaitableDialog {provider} {buttons} />
      <CommonButton onclick={onOpenDialogClick}>Open</CommonButton>
      <p>{answer}</p>
      <fieldset class="fieldset">
        <legend class="legend">Confirm dialog samples</legend>
        <div class="space-y-2">
          <!-- Confirm dialog default title sample -->
          <ConfirmDialog provider={confirmProviderDefaultTitle} />
          <CommonButton
            onclick={async () =>
              console.log(
                await confirmProviderDefaultTitle.openDialogWithDesc('Default title dialog')
              )}>Open confirm dialog (default title)</CommonButton
          >
          <!-- Confirm dialog custom title sample -->
          <ConfirmDialog provider={confirmProviderCustomTitle} />
          <CommonButton
            onclick={async () =>
              console.log(
                await confirmProviderCustomTitle.openDialog('Custom confirm', 'Custom title dialog')
              )}>Open confirm dialog (custom title)</CommonButton
          >
          <!-- Confirm dialog custom content sample -->
          <ConfirmDialog provider={confirmProviderCustomContent}>
            <ol class="list-inside list-decimal">
              <li>Custom</li>
              <li>Content</li>
              <li>Dialog</li>
            </ol>
          </ConfirmDialog>
          <CommonButton
            onclick={async () => console.log(await confirmProviderCustomContent.openDialog())}
            >Open confirm dialog (custom content)</CommonButton
          >
        </div>
      </fieldset>
      <CommonButton onclick={onTestError}>Test error</CommonButton>
      <a href="https://v2.tauri.app/plugin/dialog/" class="anchor">Some tauri page</a>
      <a href="https://v2.tauri.app/plugin/dialog/" target="_blank" class="anchor"
        >Some tauri page (blank)</a
      >
    </main>
  {:else if contentLayout === 'pattern1'}
    <div class="h-dvh w-1/2 overflow-y-scroll">
      <header class="bg-layer1 p-main-container sticky top-0 border-b border-surface-500">
        <PaneTitle>[VintageStory2024] Backups</PaneTitle>
      </header>
      <main class="bg-layer1 p-main-container vgap-contents flex flex-col">
        {@render longContent()}
      </main>
    </div>
  {:else if contentLayout === 'pattern2'}
    <div class="bg-layer1 flex h-dvh w-1/2 flex-col">
      <header class="p-main-container border-b border-surface-500">
        <PaneTitle>[VintageStory2024] Backups</PaneTitle>
      </header>
      <div class="flex-1 overflow-y-auto">
        <main class=" p-main-container vgap-contents flex flex-col">
          {@render longContent()}
        </main>
      </div>
    </div>
  {:else if contentLayout === 'pattern3'}
    <ScrollablePaneWithTitle class="bg-layer1 h-dvh w-1/2">
      {#snippet title()}
        <PaneTitle>[VintageStory2024] Backups</PaneTitle>
      {/snippet}

      <main class="p-main-container vgap-contents flex flex-col">
        {@render longContent()}
      </main>
    </ScrollablePaneWithTitle>
  {/if}
  <aside
    class="bg-layer1 p-main-container vgap-contents flex h-dvh flex-col border-l border-surface-500"
  >
    <select bind:value={contentLayout} class="select">
      <option value="default">default</option>
      <option value="pattern1">pattern 1</option>
      <option value="pattern2">pattern 2</option>
      <option value="pattern3">pattern 3</option>
    </select>
  </aside>
</AppShell>

{#snippet longContent()}
  <h3 class="h5">Backup</h3>
  <div class="hgap-common flex flex-row">
    <label for="savetag" class="shrink-0">Save tag</label>
    <input type="text" id="savetag" class="input" />
  </div>
  <div class="flex flex-row justify-end">
    <CommonButton>Backup</CommonButton>
  </div>
  <hr class="hr" />
  {#each getBackups(1) as bak, i (i)}
    <p class="">{bak.name.replaceAll('_', ' ')}</p>
  {/each}
{/snippet}
