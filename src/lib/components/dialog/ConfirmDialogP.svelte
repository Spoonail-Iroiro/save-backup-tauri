<script lang="ts">
  import type { ConfirmDialogProvider } from './ConfirmDialogProvider.svelte';
  import DialogBase from './DialogBase.svelte';
  let { provider }: PropType = $props();

  type PropType = {
    provider: ConfirmDialogProvider;
  };

  const className = 'preset-filled-primary-500';
  let buttons = $state([
    {
      id: 'OK',
      className
    },
    {
      id: 'Cancel'
    }
  ]);
</script>

<DialogBase
  bind:open={provider.isOpened}
  {buttons}
  title={provider.title}
  onAnswer={(bt) => provider.onAnswer(bt)}>{provider.description}</DialogBase
>
