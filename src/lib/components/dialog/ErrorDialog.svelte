<script module>
  export type ButtonIdType = 'Close';
  export function getProvider(): AwaitableDialogProvider<ButtonIdType> {
    return new AwaitableDialogProvider();
  }
</script>

<script lang="ts">
  import ErrorIcon from '../icons/ErrorIcon.svelte';

  import type { AwaitableDialogPropType } from './AwaitableDialog.svelte';
  import AwaitableDialog from './AwaitableDialog.svelte';
  import { AwaitableDialogProvider } from './AwaitableDialogProvider.svelte';
  import type { ButtonSpec } from './DialogBase.svelte';
  let { provider, children }: PropType = $props();

  type PropType = Omit<AwaitableDialogPropType<ButtonIdType>, 'buttons' | 'title'>;

  let buttons: ButtonSpec<ButtonIdType>[] = $state([
    {
      id: 'Close'
    }
  ]);
</script>

{#snippet title()}
  <ErrorIcon /> {provider.title ?? 'Error'}
{/snippet}

<AwaitableDialog {provider} {buttons} {title} {children} />
