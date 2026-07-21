<script lang="ts">
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { page } from '$app/state';
  import AppShell from '$lib/components/AppShell.svelte';
  import CommonButton from '$lib/components/CommonButton.svelte';
  import ErrorIcon from '$lib/components/icons/ErrorIcon.svelte';
</script>

<AppShell>
  <main class="bg-layer1 min-w-3xs max-w-lg p-4 flex flex-col vgap-contents">
    <h2 class="text-xl font-bold"><ErrorIcon /> Error</h2>
    <p>
      {page.error?.message}
    </p>
    <p class="text-surface-950-50/30">
      status code: {page.status}
    </p>
    <div class="flex flex-row justify-end gap-form-button">
      <CommonButton onclick={() => goto(resolve('/'))}>Back to Home</CommonButton>
    </div>
  </main>
</AppShell>
