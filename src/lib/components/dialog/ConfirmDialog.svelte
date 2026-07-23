<script module>
  export type ButtonIdType = 'OK' | 'Cancel';
  export function getProvider(): AwaitableDialogProvider<ButtonIdType> {
    return new AwaitableDialogProvider();
  }
</script>

<script lang="ts">
  import type { AwaitableDialogPropType } from './AwaitableDialog.svelte';
  import AwaitableDialog from './AwaitableDialog.svelte';
  import { AwaitableDialogProvider } from './AwaitableDialogProvider.svelte';
  import { type ButtonSpec } from './DialogBase.svelte';

  import QIcon from '@lucide/svelte/icons/circle-question-mark';
  let { provider, children }: PropType = $props();

  type PropType = Omit<AwaitableDialogPropType<ButtonIdType>, 'buttons' | 'title'>;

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

{#snippet title()}
  <QIcon class="inline" /> {provider.title ?? 'Confirm'}
{/snippet}

<AwaitableDialog {buttons} {provider} {title} {children} />
