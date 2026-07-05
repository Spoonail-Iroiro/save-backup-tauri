<script lang="ts">
  import DialogBase, { type PropType as BasePropType } from './DialogBase.svelte';
  let { title, open = $bindable(), children }: PropType = $props();

  type PropType = Omit<BasePropType<'Close'>, 'buttons' | 'onAnswer'>;

  let buttons = $state([
    {
      id: 'Close'
    }
  ]);
</script>

<DialogBase bind:open {buttons} {title} onAnswer={() => {}}>{@render children()}</DialogBase>
