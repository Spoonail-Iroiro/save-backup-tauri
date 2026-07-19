<script lang="ts">
  import AppShell from '$lib/components/AppShell.svelte';
  import CommonButton from '$lib/components/CommonButton.svelte';
  import DialogBase, { type ButtonSpec } from '$lib/components/dialog/DialogBase.svelte';
  import PaneTitle from '$lib/components/PaneTitle.svelte';
  import ScrollablePaneWithTitle from '$lib/components/ScrollablePaneWithTitle.svelte';
  import { getBackups } from '$lib/mock/mock-data';
  import { commands } from '$lib/types/bindings';

  type ButtonType = 'OK' | 'Cancel';

  let title = $state('Foo');
  let open = $state(false);
  let answer: ButtonType = $state('Cancel');

  let contentLayout = $state('default');

  let buttons: ButtonSpec<ButtonType>[] = [
    {
      id: 'OK'
    },
    {
      id: 'Cancel',
      isDefault: true
    }
  ];

  async function onTestError() {
    const result = await commands.errorCmdSample();
    console.log(result);
  }
</script>

<AppShell>
  {#if contentLayout === 'default'}
    <main class="bg-layer1 w-1/2 h-dvh p-main-container flex flex-col vgap-contents">
      <DialogBase {title} bind:open {buttons} onAnswer={(bt) => (answer = bt)}
        >Confirm dialog</DialogBase
      >
      <CommonButton onclick={() => (open = true)}>Open</CommonButton>
      <p>{answer}</p>
      <CommonButton onclick={onTestError}>Test error</CommonButton>
      <a href="https://v2.tauri.app/plugin/dialog/">Some tauri page</a>
      <a href="https://v2.tauri.app/plugin/dialog/" target="_blank">Some tauri page (blank)</a>
    </main>
  {:else if contentLayout === 'pattern1'}
    <div class="w-1/2 h-dvh overflow-y-scroll">
      <header class="bg-layer1 p-main-container border-b border-surface-500 sticky top-0">
        <PaneTitle>[VintageStory2024] Backups</PaneTitle>
      </header>
      <main class="bg-layer1 p-main-container flex flex-col vgap-contents">
        {@render longContent()}
      </main>
    </div>
  {:else if contentLayout === 'pattern2'}
    <div class="w-1/2 h-dvh flex flex-col bg-layer1">
      <header class="p-main-container border-b border-surface-500">
        <PaneTitle>[VintageStory2024] Backups</PaneTitle>
      </header>
      <div class="flex-1 overflow-y-auto">
        <main class=" p-main-container flex flex-col vgap-contents">
          {@render longContent()}
        </main>
      </div>
    </div>
  {:else if contentLayout === 'pattern3'}
    <ScrollablePaneWithTitle class="w-1/2 h-dvh bg-layer1">
      {#snippet title()}
        <PaneTitle>[VintageStory2024] Backups</PaneTitle>
      {/snippet}

      <main class="p-main-container flex flex-col vgap-contents">
        {@render longContent()}
      </main>
    </ScrollablePaneWithTitle>
  {/if}
  <aside
    class="bg-layer1 h-dvh p-main-container flex flex-col vgap-contents border-l border-surface-500"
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
  <div class="flex flex-row hgap-common">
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
