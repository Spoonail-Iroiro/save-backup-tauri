<script lang="ts">
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import AppShell from '$lib/components/AppShell.svelte';
  import CommonButton from '$lib/components/CommonButton.svelte';
  import PaneTitle from '$lib/components/PaneTitle.svelte';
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
    <ScrollablePaneWithTitle class="flex-1/2 h-dvh bg-layer1">
      {#snippet title()}
        <PaneTitle>{data.profile?.name}</PaneTitle>
      {/snippet}
      <div class="flex flex-col p-main-container vgap-contents">
        <p>
          <CommonButton onclick={() => goto(resolve('/'))}>Back to home</CommonButton>
        </p>
      </div>
    </ScrollablePaneWithTitle>
  </main>
</AppShell>

<!-- Page content -->

<!-- <footer>
  <NiceLinks />
</footer> -->

<!-- Style -->
<style>
</style>
