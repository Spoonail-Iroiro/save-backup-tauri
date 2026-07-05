<script lang="ts">
  import type { ButtonIdType, ConfirmDialogProvider } from './ConfirmDialogProvider.svelte';
  import DialogBase, { type ButtonSpec } from './DialogBase.svelte';
  let { provider }: PropType = $props();

  type PropType = {
    provider: ConfirmDialogProvider;
  };

  const className = 'preset-filled-primary-500';
  let buttons: ButtonSpec<ButtonIdType>[] = [
    {
      id: 'OK',
      className
    },
    {
      id: 'Cancel',
      isDefault: true
    }
  ];
</script>

<DialogBase
  bind:open={provider.isOpened}
  {buttons}
  title={provider.title}
  onAnswer={(bt) => provider.onAnswer(bt)}>{provider.description}</DialogBase
>
