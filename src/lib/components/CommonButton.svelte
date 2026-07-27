<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLButtonAttributes } from 'svelte/elements';

  let {
    class: className = '',
    size = 'btn-base',
    color = 'surface',
    children,
    ...attributes
  }: PropType = $props();

  type PropType = {
    class?: string;
    size?: string;
    color?: ButtonColor;
    children: Snippet;
  } & HTMLButtonAttributes;

  type ButtonColor = 'surface' | 'error';
  const classDict = {
    surface: [
      'preset-outlined-surface-500',
      'active:text-surface-700-300' //
    ],
    error: [
      'preset-outlined-error-200-800',
      'not-disabled:not-active:hover:preset-filled-error-200-800',
      'active:preset-filled-error-100-900'
    ]
  };
</script>

<button class={['btn', size, classDict[color], className]} {...attributes}
  >{@render children()}</button
>
