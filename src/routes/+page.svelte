<script lang="ts">
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import AppShell from '$lib/components/AppShell.svelte';
  import CommonButton from '$lib/components/CommonButton.svelte';
  import type { ProfileSummary } from '$lib/types/profile';
  import type { PageProps } from './$types';

  let { data }: PageProps = $props();

  let selected: ProfileSummary | null = $state(null);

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
  // TODO: create an EDIT page reusing NEW page
  function goToEdit() {
    if (selected == null) return;
    goto(resolve(`/profiles/${selected.id}/backups`));
  }
</script>

<!-- Page content -->

<AppShell>
  <main class="w-full h-dvh flex flex-row">
    <!-- Left pane -->
    <div class="flex-2/3 max-h-dvh p-main-container table-wrap scrollbar-gutter-stable">
      <table class="table">
        <tbody class="[&>tr]:hover:bg-surface-100-900 [&>tr.sel]:bg-surface-200-800">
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
      class="bg-layer1 flex-1/3 min-w-3xs max-h-dvh p-main-container flex flex-col vgap-contents"
    >
      <p><CommonButton onclick={goToBackups} size="btn-lg">Go→</CommonButton></p>
      <p><CommonButton onclick={goToEdit}>Edit</CommonButton></p>
      <hr class="hr" />
      <p><CommonButton onclick={goToNew}>New</CommonButton></p>

      <a href={resolve('/playground')}>Test</a>
    </div>
  </main>
</AppShell>

<!-- Style -->
<style>
</style>
