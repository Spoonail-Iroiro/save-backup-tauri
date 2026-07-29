<script lang="ts">
  import { goto, invalidate } from '$app/navigation';
  import { resolve } from '$app/paths';
  import AppShell from '$lib/components/AppShell.svelte';
  import CommonButton from '$lib/components/CommonButton.svelte';
  import CommonIconButton from '$lib/components/CommonIconButton.svelte';
  import MessageDialog, {
    getProvider as getMessageDialogProvider
  } from '$lib/components/dialog/MessageDialog.svelte';
  import ModalScreen from '$lib/components/ModalScreen.svelte';
  import PaneTitle from '$lib/components/PaneTitle.svelte';
  import PathArea from '$lib/components/PathArea.svelte';
  import PathText from '$lib/components/PathText.svelte';
  import ScrollablePaneWithTitle from '$lib/components/ScrollablePaneWithTitle.svelte';
  import { depKeys } from '$lib/depends/keys';
  import { toaster } from '$lib/singleton/toaster';
  import { commands } from '$lib/types/bindings';
  import ChevronDIcon from '@lucide/svelte/icons/chevron-down';
  import ChevronRIcon from '@lucide/svelte/icons/chevron-right';
  import CheckIcon from '@lucide/svelte/icons/circle-check';
  import FolderIcon from '@lucide/svelte/icons/folder-open';
  import { Collapsible } from '@skeletonlabs/skeleton-svelte';
  import { getConfirmDialogContext, getErrorDialogContext } from '../../../context';
  import type { PageProps } from './$types';

  let { data }: PageProps = $props();

  let backups = $derived(
    data.backupNames.map((b) => ({
      name: b
    }))
  );

  let locations = $derived([
    {
      name: 'Source',
      path: data.profile?.source_dir ?? ''
    },
    {
      name: 'Backup root',
      path: data.profile?.backup_root ?? ''
    },
    {
      name: 'Restore',
      path: data.profile?.restore_dir ?? ''
    }
  ]);

  let errorDialogProvider = getErrorDialogContext();
  let confirmDialogProvider = getConfirmDialogContext();
  let successDialogProvider = getMessageDialogProvider();
  let isModalScreenOpen = $state(false);

  let selected: { name: string } | null = $state(null);

  function onRowClick(backup: { name: string }) {
    selected = backup;
  }

  let saveTag = $state('');

  async function setModalScreen(isOpen: boolean) {
    isModalScreenOpen = isOpen;
  }

  async function onTakeBackup() {
    let profile = data.profile;
    if (profile == null) return;
    let result = await commands.createNewBackupName(profile.id, saveTag === '' ? null : saveTag);

    if (result.status === 'error') {
      errorDialogProvider.openDialog({ desc: result.error.message });
      return;
    }

    const backupName = result.data;

    let ans = await confirmDialogProvider.openDialog({
      desc: backupConfirm,
      data: {
        backupName: backupName
      }
    });

    if (ans === 'Cancel') {
      return;
    }

    let modalBackup = async () => {
      await setModalScreen(true);
      try {
        let backupResult = await commands.takeBackup(profile.id, backupName);
        return backupResult;
      } finally {
        setModalScreen(false);
      }
    };

    let backupResult = await modalBackup();

    if (backupResult.status === 'error') {
      errorDialogProvider.openDialog({ desc: backupResult.error.message });
      return;
    }

    // successDialogProvider.openDialog({desc: 'Backup successed!'});
    toaster.success({
      description: `Backup ${backupName} has been taken successfully`,
      duration: 5000
    });

    invalidate(depKeys.backups(profile.id));
    saveTag = '';
  }

  async function onRestore() {
    let profile = data.profile;
    if (profile == null) return;
    if (selected == null) return;
    let backupName = selected.name;

    let ans = await confirmDialogProvider.openDialog({
      desc: restoreConfirm,
      data: {
        backupName: backupName
      }
    });
    if (ans === 'Cancel') {
      return;
    }

    let modalRestore = async () => {
      await setModalScreen(true);
      try {
        let result = await commands.restoreFromBackup(profile.id, backupName);
        return result;
      } finally {
        setModalScreen(false);
      }
    };

    let result = await modalRestore();

    if (result.status === 'error') {
      errorDialogProvider.openDialog({ desc: result.error.message });
      return;
    }

    toaster.success({
      description: `Backup ${backupName} has been restored to ${profile.source_dir} successfully`,
      duration: 5000
    });
  }
</script>

{#snippet backupConfirm(data: { backupName: string })}
  Backup <mark class="hi wrap-anywhere">{data.backupName}</mark>
  will be taken.
{/snippet}
{#snippet restoreConfirm(data: { backupName: string })}
  Restore backup <mark class="hi wrap-anywhere">{data.backupName}</mark>?
{/snippet}

<AppShell>
  <main class="flex h-dvh w-full flex-row">
    <!-- Left pane -->
    <!-- Backups table -->
    <div class="p-main-container max-h-dvh table-wrap flex-1/2 scrollbar-gutter-stable">
      {#key backups}
        <table class="table text-xs">
          <tbody class="[&>tr]:hover:bg-surface-950-50/5 [&>tr.sel]:bg-surface-950-50/10">
            {#each backups as b (b.name)}
              <tr onclick={() => onRowClick(b)} class={[{ sel: b.name === selected?.name }]}>
                <td class="wrap-anywhere">{b.name}</td>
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
        <!-- Backup section -->
        <fieldset class="vgap-contents fieldset flex flex-col">
          <legend class="legend">Backup</legend>
          <div class="gap-form-button">
            <label for="save_tag" class="muted label"
              ><span class="label-text">Save Tag</span>
              <input
                type="text"
                bind:value={saveTag}
                id="save_tag"
                class="input"
                autocomplete="off"
              />
            </label>
          </div>
          <div class="flex flex-row justify-end">
            <CommonButton onclick={onTakeBackup}>Backup</CommonButton>
          </div>
        </fieldset>
        <!-- Restore section -->
        <fieldset
          class="fieldset"
          disabled={selected == null}
          class:pointer-events-none={selected == null}
        >
          <legend class="legend">Restore</legend>
          <div class="vgap-contents flex flex-col">
            <div class="">
              <p class="muted text-sm font-medium">Selected:</p>
              <p class="wrap-anywhere">{selected?.name ?? '-'}</p>
            </div>
            <div class="gap-form-button flex flex-row items-baseline justify-end">
              <CommonButton onclick={onRestore}>Restore</CommonButton>
            </div>
          </div>
        </fieldset>
        <!-- Locations (collapsible) -->
        <Collapsible class="border-outlined-container gap-0 rounded-container">
          <div class="flex w-full flex-row bg-surface-100 px-3 py-2 dark:bg-surface-800">
            <Collapsible.Trigger
              class="text-sm font-medium text-surface-700-300 hover:text-surface-500"
            >
              <Collapsible.Indicator class="group flex flex-row items-center gap-1">
                <ChevronRIcon class="block size-elem-base group-data-[state=open]:hidden" />
                <ChevronDIcon class="hidden size-elem-base group-data-[state=open]:block" />
                <span>Locations</span>
              </Collapsible.Indicator>
            </Collapsible.Trigger>
          </div>
          <Collapsible.Content>
            {#each locations as loc, i (i)}
              <section class="p-inner-container border-t border-surface-200-800">
                <PathArea>
                  <div class="hgap-common flex flex-row items-center">
                    <span class="font-medium text-surface-500">
                      {loc.name}<br />
                    </span>
                    <CommonIconButton
                      size="btn-icon-sm p-1 text-surface-700-300"
                      onclick={async () => {
                        const result = await commands.revealPath(loc.path);
                        if (result.status === 'error') {
                          errorDialogProvider.openDialog({ desc: result.error.message });
                          return;
                        }
                      }}
                    >
                      <FolderIcon />
                    </CommonIconButton>
                  </div>
                  <span class="font-mono text-surface-700-300">
                    <PathText path={loc.path} />
                  </span>
                </PathArea>
              </section>
            {/each}
          </Collapsible.Content>
        </Collapsible>
        <hr class="hr" />
        <p>
          <CommonButton onclick={() => goto(resolve('/'))}>Back to Home</CommonButton>
        </p>
      </div>
    </ScrollablePaneWithTitle>
  </main>
  <MessageDialog provider={successDialogProvider}>
    {#snippet title()}
      <CheckIcon class="inline" /> Success
    {/snippet}
  </MessageDialog>
  <ModalScreen bind:open={isModalScreenOpen} />
</AppShell>

<style lang="postcss">
</style>
