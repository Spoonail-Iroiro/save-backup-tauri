<script lang="ts">
  import AppShell from '$lib/components/AppShell.svelte';
  import CommonButton from '$lib/components/CommonButton.svelte';
  import { getConfirmDialogContext, getErrorDialogContext } from '../context';
  import PlaygroundLinks from './PlaygroundLinks.svelte';

  let confirmDialogProvider = getConfirmDialogContext();
  let errorDialogProvider = getErrorDialogContext();
</script>

{#snippet confirmSample(data: { value: number })}
  Value: <mark class="hi">{data.value}</mark>
{/snippet}
{#snippet confirmSample2()}
  Value: <mark class="hi">No snippet args</mark>
{/snippet}
{#snippet errorSample(data: { value: number })}
  Error: <mark class="hi">{data.value}</mark>
{/snippet}
{#snippet errorSample2()}
  Error: <mark class="hi">No snippet args</mark>
{/snippet}

<AppShell>
  <main class="bg-layer1 p-main-container vgap-contents flex h-dvh w-1/2 flex-col overflow-auto">
    <fieldset class="fieldset">
      <legend class="legend">Global dialog samples</legend>
      <div class="vgap-contents flex flex-col">
        <CommonButton
          onclick={() =>
            confirmDialogProvider.openDialog({ desc: confirmSample, data: { value: 3 } })}
          >Open confirm dialog</CommonButton
        >
        <CommonButton onclick={() => confirmDialogProvider.openDialog({ desc: confirmSample2 })}
          >Open confirm dialog (no snippet args)</CommonButton
        >
        <CommonButton
          onclick={() => errorDialogProvider.openDialog({ desc: errorSample, data: { value: 5 } })}
          >Open error dialog</CommonButton
        >
        <CommonButton
          onclick={() =>
            errorDialogProvider.openDialog({
              title: 'Error!!!',
              desc: errorSample2
            })}>Open error dialog (custom title)</CommonButton
        >
      </div>
    </fieldset>
    <PlaygroundLinks />
  </main>
</AppShell>

<style lang="postcss">
</style>
