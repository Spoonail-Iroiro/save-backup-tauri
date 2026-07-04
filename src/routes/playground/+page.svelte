<script lang="ts">
  import AppShell from '$lib/components/AppShell.svelte';
  import type { PageProps } from './$types';

  let { data }: PageProps = $props();
</script>

<AppShell>
  <main class="bg-layer1 w-1/2 h-dvh p-main-container flex flex-col vgap-contents">
    <p>{JSON.stringify(data.summaries, null, 2)}</p>
  </main>
</AppShell>
