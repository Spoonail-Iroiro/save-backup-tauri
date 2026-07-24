<script lang="ts">
  import { resolve } from '$app/paths';
  import AppShell from '$lib/components/AppShell.svelte';
  import CommonButton from '$lib/components/CommonButton.svelte';
  import { toaster } from '$lib/singleton/toaster';
  import CheckIcon from '@lucide/svelte/icons/circle-check';

  let sampleText = 'Backup "Save_2022_102010030203_memo" has been taken successfully';

  function onclickSuccess() {
    toaster.success({
      description: sampleText,
      duration: 4000
    });
  }
  function onclickInfo() {
    toaster.info({
      description: sampleText,
      duration: 4000
    });
  }
</script>

<AppShell>
  <main class="bg-layer1 p-main-container vgap-contents flex h-dvh w-1/2 flex-col overflow-auto">
    <p>
      <CommonButton onclick={onclickInfo}>Toast</CommonButton>
    </p>
    <p>
      <CommonButton onclick={onclickSuccess}>Toast (Success)</CommonButton>
    </p>
    <p>
      <a href={resolve('/')} class="anchor">Back to Home</a>
    </p>
    <hr class="hr" />
    <a href={resolve('/playground/log1')} class="anchor">log1</a>
    <div class="toast-shape border border-success-500 bg-success-50-950 text-surface-700-300">
      {sampleText}
    </div>
    <div class="toast-shape border border-success-300-700 bg-surface-50-950 text-surface-700-300">
      {sampleText}
    </div>
    <div class="toast-shape border border-surface-300-700 bg-surface-50-950 text-success-950-50">
      {sampleText}
    </div>
    <div class="toast-shape preset-tonal-success">
      {sampleText}
    </div>
    <div class="toast-shape border-successish bg-successish border text-success-950-50">
      {sampleText}
    </div>
    <div class="toast-shape border border-surface-300-700 bg-surface-50-950 text-surface-700-300">
      <CheckIcon class="inline text-success-500" />
      {sampleText}
    </div>
  </main>
</AppShell>

<style lang="postcss">
  .toast-shape {
    padding-block: calc(var(--spacing) * 2);
    padding-inline: calc(var(--spacing) * 3);
    border-radius: var(--radius-container);
  }
</style>
