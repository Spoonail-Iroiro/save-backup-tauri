<script lang="ts">
  import CommonButton from '$lib/components/CommonButton.svelte';
  import AwaitableDialog from '$lib/components/dialog/AwaitableDialog.svelte';
  import { AwaitableDialogProvider } from '$lib/components/dialog/AwaitableDialogProvider.svelte';
  import ConfirmDialog, {
    getProvider as getConfirmProvider
  } from '$lib/components/dialog/ConfirmDialog.svelte';
  import { type ButtonSpec } from '$lib/components/dialog/DialogBase.svelte';

  type ButtonType = 'OK' | 'Cancel';

  let answer: ButtonType = $state('Cancel');

  let provider = $state(new AwaitableDialogProvider<ButtonType>());

  let buttons: ButtonSpec<ButtonType>[] = [
    {
      id: 'OK'
    },
    {
      id: 'Cancel',
      isDefault: true
    }
  ];

  let confirmProviderDefaultTitle = $state(getConfirmProvider());
  let confirmProviderCustomTitle = $state(getConfirmProvider());
  let confirmProviderCustomContent = $state(getConfirmProvider());

  async function onOpenDialogClick() {
    answer = await provider.openDialog({ title: 'title', desc: 'description' });
  }
</script>

<fieldset class="fieldset">
  <legend class="legend"> Dialog answer sample </legend>
  <div class="space-y-2">
    <AwaitableDialog {provider} {buttons} />
    <CommonButton onclick={onOpenDialogClick}>Open</CommonButton>
    <p>{answer}</p>
  </div>
</fieldset>
<fieldset class="fieldset">
  <legend class="legend">Confirm dialog samples</legend>
  <div class="space-y-2">
    <!-- Confirm dialog default title sample -->
    <ConfirmDialog provider={confirmProviderDefaultTitle} />
    <CommonButton
      onclick={async () =>
        console.log(await confirmProviderDefaultTitle.openDialog({ desc: 'Default title dialog' }))}
      >Open confirm dialog (default title)</CommonButton
    >
    <!-- Confirm dialog custom title sample -->
    <ConfirmDialog provider={confirmProviderCustomTitle} />
    <CommonButton
      onclick={async () =>
        console.log(
          await confirmProviderCustomTitle.openDialog({
            title: 'Custom confirm',
            desc: 'Custom title dialog'
          })
        )}>Open confirm dialog (custom title)</CommonButton
    >
    <!-- Confirm dialog custom content sample -->
    {#snippet customContent(data: { foo: string })}
      <ol class="list-inside list-decimal">
        <li>Custom</li>
        <li>Content</li>
        <li>Dialog</li>
        <li>Data: {data.foo}</li>
      </ol>
    {/snippet}
    <ConfirmDialog provider={confirmProviderCustomContent} />
    <CommonButton
      onclick={async () =>
        console.log(
          await confirmProviderCustomContent.openDialog({
            desc: customContent,
            data: { foo: 'Foo' }
          })
        )}>Open confirm dialog (custom content)</CommonButton
    >
  </div>
</fieldset>
