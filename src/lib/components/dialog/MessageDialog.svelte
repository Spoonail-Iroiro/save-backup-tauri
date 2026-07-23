<script module>
  export type ButtonIdType = 'Close';
  export function getProvider(): AwaitableDialogProvider<ButtonIdType> {
    return new AwaitableDialogProvider();
  }
</script>

<script lang="ts">
  import type { AwaitableDialogPropType } from './AwaitableDialog.svelte';
  import AwaitableDialog from './AwaitableDialog.svelte';
  import { AwaitableDialogProvider } from './AwaitableDialogProvider.svelte';
  import type { ButtonSpec } from './DialogBase.svelte';
  let { provider, title, children }: PropType = $props();

  type PropType = Omit<AwaitableDialogPropType<ButtonIdType>, 'buttons'>;

  let buttons: ButtonSpec<ButtonIdType>[] = $state([
    {
      id: 'Close'
    }
  ]);
</script>

<AwaitableDialog {provider} {buttons} {title} {children} />
