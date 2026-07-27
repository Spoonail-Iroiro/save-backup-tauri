<script lang="ts">
  import { dev } from '$app/environment';
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import AppShell from '$lib/components/AppShell.svelte';
  import CommonButton from '$lib/components/CommonButton.svelte';
  import CommonIconButton from '$lib/components/CommonIconButton.svelte';
  import LightSwitch from '$lib/components/LightSwitch.svelte';
  import PaneTitle from '$lib/components/PaneTitle.svelte';
  import PathText from '$lib/components/PathText.svelte';
  import hideDev from '$lib/dev/hide-dev.svelte';
  import HideDevSwitch from '$lib/dev/HideDevSwitch.svelte';
  import { commands, type ProfileSummary } from '$lib/types/bindings';
  import CircleArrowRight from '@lucide/svelte/icons/circle-arrow-right';
  import FolderOpenIcon from '@lucide/svelte/icons/folder-open';
  import type { PageProps } from './$types';

  let { data }: PageProps = $props();

  let selected = $state<ProfileSummary | null>(null);

  $effect(() => {
    if (data.summaries.length > 0) {
      selected = data.summaries[0];
    } else {
      selected = null;
    }
  });

  let selectedProfileInfo = $derived({
    name: selected != null ? `${selected.name}` : '(Select from list)',
    source_dir: selected?.source_dir ?? '-'
  });

  const buttonWidth = 'min-w-[10ch]';

  function onRowClick(profile: ProfileSummary) {
    selected = profile;
  }

  function goToBackups() {
    if (selected == null) return;
    goto(resolve(`/profiles/${selected.id}/backups`));
  }

  function goToNew() {
    goto(resolve(`/profiles/new`));
  }

  function goToFork() {
    // TODO
  }

  function onDelete() {
    //TODO
  }

  function goToEdit() {
    if (selected == null) return;
    goto(resolve(`/profiles/${selected.id}/edit`));
  }

  async function revealProfileDir() {
    const result = await commands.revealProfileDir();
    if (result.status === 'error') {
      // FIXME: show dialog
      console.error(result.error.message);
    }
  }
</script>

<!-- Page content -->

<AppShell>
  <main class="flex h-dvh w-full flex-row">
    <!-- Left pane -->
    <div class="p-main-container max-h-dvh table-wrap flex-3/5 scrollbar-gutter-stable">
      <table class="table">
        <tbody class="[&>tr]:hover:bg-surface-950-50/5 [&>tr.sel]:bg-surface-950-50/10">
          {#each data.summaries as p (p.id)}
            <tr onclick={() => onRowClick(p)} class={[{ sel: p.id === selected?.id }]}>
              <td>{p.name}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
    <!-- Right pane -->
    <div
      class="bg-layer1 p-main-container vgap-contents flex max-h-dvh min-w-3xs flex-2/5 flex-col"
    >
      {#if data.summaries.length > 0}
        <section
          class="p-inner-container border-outlined-container vgap-contents flex flex-col rounded-container"
        >
          <div>
            <p class={['muted', 'text-xs']}>
              {#if selected != null}Selected:{:else}{/if}
            </p>
            <PaneTitle class={selected != null ? '' : 'text-surface-500'}
              >{selectedProfileInfo.name}</PaneTitle
            >
            <p class="font-mono text-xs text-surface-500">
              Backups for <PathText path={selectedProfileInfo.source_dir} />
            </p>
          </div>
          <p>
            <CommonButton onclick={goToBackups} size="btn-xl" disabled={selected == null}
              ><CircleArrowRight />Go</CommonButton
            >
          </p>
          <div class="space-y-2">
            <hr class="hr" />
            <p class="text-sm font-medium text-surface-500">Manage Profile</p>
          </div>
          <p>
            <CommonButton onclick={goToEdit} disabled={selected == null} class={buttonWidth}
              >Edit</CommonButton
            >
          </p>
          <p>
            <CommonButton
              onclick={goToFork}
              disabled={selected == null}
              class={buttonWidth}
              title="Create new profile with same source">Fork</CommonButton
            >
          </p>
          <p>
            <CommonButton
              onclick={onDelete}
              disabled={selected == null}
              color="error"
              class={buttonWidth}>Delete</CommonButton
            >
          </p>
        </section>
      {/if}
      <fieldset class="fieldset">
        <legend class="legend">Create</legend>
        <div class="vgap-contents flex flex-col">
          <p><CommonButton onclick={goToNew} class={buttonWidth}>New</CommonButton></p>
        </div>
      </fieldset>

      {#if dev && !hideDev.hideDev}
        <fieldset class="fieldset">
          <legend class="legend">Dev</legend>
          <div class="space-y-3">
            <CommonButton size="btn-xs" onclick={() => (selected = null)}>Clear select</CommonButton
            >
            <p>
              <a href={resolve('/playground')} class="anchor">Test</a>
            </p>
          </div>
        </fieldset>
      {/if}
      <div class="flex-1"></div>
      <div class="hgap-common flex flex-row items-start">
        <LightSwitch />
        <CommonIconButton
          onclick={revealProfileDir}
          size="btn-icon-lg"
          title="Reveal profile directory"><FolderOpenIcon /></CommonIconButton
        >

        {#if dev}
          <HideDevSwitch />
        {/if}
      </div>
    </div>
  </main>
</AppShell>

<style></style>
