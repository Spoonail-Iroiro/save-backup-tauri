<script lang="ts">
  import { dev } from '$app/environment';
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import AppShell from '$lib/components/AppShell.svelte';
  import CommonButton from '$lib/components/CommonButton.svelte';
  import CommonIconButton from '$lib/components/CommonIconButton.svelte';
  import LightSwitch from '$lib/components/LightSwitch.svelte';
  import { commands, type ProfileSummary } from '$lib/types/bindings';
  import CircleArrowRight from '@lucide/svelte/icons/circle-arrow-right';
  import FolderOpenIcon from '@lucide/svelte/icons/folder-open';
  import type { PageProps } from './$types';

  let { data }: PageProps = $props();

  let selected: ProfileSummary | null = $state(null);

  $effect(() => {
    if (data.summaries.length > 0) {
      selected = data.summaries[0];
    } else {
      selected = null;
    }
  });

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
    <div class="p-main-container max-h-dvh table-wrap flex-2/3 scrollbar-gutter-stable">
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
      class="bg-layer1 p-main-container vgap-contents flex max-h-dvh min-w-3xs flex-1/3 flex-col"
    >
      <p>
        <CommonButton onclick={goToBackups} size="btn-lg"><CircleArrowRight />Go</CommonButton>
      </p>
      <p><CommonButton onclick={goToEdit}>Edit</CommonButton></p>
      <hr class="hr" />
      <p><CommonButton onclick={goToNew}>New</CommonButton></p>
      {#if dev}
        <hr class="hr" />
        <a href={resolve('/playground')} class="anchor">Test</a>
      {/if}
      <div class="flex-1"></div>
      <div class="hgap-common flex flex-row items-start">
        <LightSwitch />
        <CommonIconButton
          onclick={revealProfileDir}
          size="btn-icon-lg"
          title="Reveal profile directory"><FolderOpenIcon /></CommonIconButton
        >
      </div>
    </div>
  </main>
</AppShell>

<!-- Style -->
<style>
</style>
