<script module>
  export type AwaitableDialogPropType<U extends string> = {
    provider: AwaitableDialogProvider<U>;
    buttons: ButtonSpec<U>[];
    title?: Snippet | null;
    children?: Snippet | null;
  };
</script>

<script lang="ts" generics="T extends string">
  import type { Snippet } from 'svelte';
  import type { AwaitableDialogProvider } from './AwaitableDialogProvider.svelte';
  import DialogBase, { type ButtonSpec } from './DialogBase.svelte';
  let { provider, buttons, title, children }: AwaitableDialogPropType<T> = $props();
</script>

{#snippet titleForBase()}
  {#if title == null}
    {provider.title}
  {:else}
    {@render title()}
  {/if}
{/snippet}

{#snippet childrenForBase()}
  {#if provider.description == null}
    {@render children?.()}
  {:else if typeof provider.description === 'string'}
    <div class="whitespace-pre-line">
      {provider.description}
    </div>
  {:else}
    {@render provider.description(provider.data)}
  {/if}
{/snippet}

<DialogBase
  bind:open={provider.isOpened}
  {buttons}
  onAnswer={(bt) => provider.onAnswer(bt)}
  title={titleForBase}
>
  {@render childrenForBase()}
</DialogBase>
