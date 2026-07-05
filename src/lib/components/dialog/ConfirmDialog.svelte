<script lang="ts">
  import DialogBase, { type PropType as BasePropType } from './DialogBase.svelte';
  let { title, onAnswer, open = $bindable(), children }: PropType = $props();

  type PropType = Omit<BasePropType<string>, 'buttons'>;

  const className = 'preset-filled-primary-500';
  let buttons = $state([
    {
      id: 'OK',
      className
    },
    {
      id: 'Close',
      display: 'Cancel'
    }
  ]);
</script>

<DialogBase bind:open {buttons} {title} {onAnswer}>{@render children()}</DialogBase>
