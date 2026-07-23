<script lang="ts">
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import AppShell from '$lib/components/AppShell.svelte';
  import CommonButton from '$lib/components/CommonButton.svelte';
  import PaneTitle from '$lib/components/PaneTitle.svelte';
  import PathArea from '$lib/components/PathArea.svelte';
  import PathText from '$lib/components/PathText.svelte';
  import ScrollablePaneWithTitle from '$lib/components/ScrollablePaneWithTitle.svelte';
  import type { PageProps } from './$types';

  let { data }: PageProps = $props();

  let backups = $derived(
    data.backupNames.map((b) => ({
      name: b
    }))
  );

  let selected: { name: string } | null = $state(null);

  function onRowClick(backup: { name: string }) {
    selected = backup;
  }

  async function onTakeBackup() {}

  async function onRestore() {}
</script>

<AppShell>
  <main class="flex h-dvh w-full flex-row">
    <!-- Left pane -->
    <div class="p-main-container max-h-dvh table-wrap flex-1/2 scrollbar-gutter-stable">
      {#key backups}
        <table class="table text-xs">
          <tbody class="[&>tr]:hover:bg-surface-950-50/5 [&>tr.sel]:bg-surface-950-50/10">
            {#each backups as b (b.name)}
              <tr onclick={() => onRowClick(b)} class={[{ sel: b.name === selected?.name }]}>
                <td>{b.name}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      {/key}
    </div>
    <!-- Right pane -->
    <ScrollablePaneWithTitle class="bg-layer1 h-dvh max-w-1/2 flex-1/2">
      {#snippet title()}
        <PaneTitle>[{data.profile?.name}] Backups</PaneTitle>
      {/snippet}
      <div class="p-main-container vgap-contents flex flex-col">
        <fieldset class="vgap-contents fieldset flex flex-col">
          <legend class="legend">Backup</legend>
          <div class="gap-form-button">
            <label for="save_tag" class="muted label"
              ><span class="label-text">Save Tag</span>
              <input type="text" id="save_tag" class="input" autocomplete="off" />
            </label>
          </div>
          <div class="flex flex-row justify-end">
            <CommonButton onclick={onTakeBackup}>Backup</CommonButton>
          </div>
        </fieldset>
        <fieldset class="vgap-contents fieldset flex flex-col">
          <legend class="legend">Restore</legend>
          <div class="gap-form-button flex flex-row items-baseline justify-end">
            <p class="muted">For selected backup:</p>
            <CommonButton onclick={onRestore}>Restore</CommonButton>
          </div>
        </fieldset>
        <PathArea>
          Source:<br />
          <PathText path={data.profile?.source_dir ?? ''} />
        </PathArea>
        <PathArea>
          Backup Root:<br />
          <PathText path={data.profile?.backup_root ?? ''} />
        </PathArea>
        <PathArea>
          Restore:<br />
          <PathText path={data.profile?.restore_dir ?? ''} />
        </PathArea>
        <!-- <PathArea>
          Test text:<br />
          {data.profile?.backup_root.replaceAll('-', 'a') ?? ''}
        </PathArea> -->
        <hr class="hr" />
        <p>
          <CommonButton onclick={() => goto(resolve('/'))}>Back to Home</CommonButton>
        </p>
      </div>
    </ScrollablePaneWithTitle>
  </main>
</AppShell>
