<script lang="ts">
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import AppShell from '$lib/components/AppShell.svelte';
  import CommonButton from '$lib/components/CommonButton.svelte';
  import { getBackups, getProfiles } from '$lib/mock/mock-data';
  import type { PageProps } from './$types';

  let { data }: PageProps = $props();

  const backups = getBackups(30);

  let selected: { name: string } | null = $state(null);

  function onRowClick(backup: { name: string }) {
    selected = backup;
  }
</script>

<AppShell>
  <main class="w-full h-dvh flex flex-row">
    <!-- Left pane -->
    <div class="flex-1/2 max-h-dvh p-main-container table-wrap scrollbar-gutter-stable">
      <table class="table text-xs">
        <tbody class="[&>tr]:hover:bg-surface-100-900 [&>tr.sel]:bg-surface-200-800">
          {#each backups as b (b.name)}
            <tr onclick={() => onRowClick(b)} class={[{ sel: b.name === selected?.name }]}>
              <td>{b.name}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
    <!-- Right pane -->
    <div class="flex-1/2 max-h-dvh p-main-container bg-layer1 flex flex-col vgap-contents">
      <h2 class="h3">{data.profileId}</h2>
      <p>
        <CommonButton onclick={() => goto(resolve('/'))}>Back to home</CommonButton>
      </p>
    </div>
  </main>
</AppShell>

<!-- Page content -->

<!-- <footer>
  <NiceLinks />
</footer> -->

<!-- Style -->
<style>
</style>
