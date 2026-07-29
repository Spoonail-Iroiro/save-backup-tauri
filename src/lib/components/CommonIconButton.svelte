<script lang="ts">
  let {
    class: className = '',
    onclick = null,
    size = 'btn-icon-base',
    disabled = false,
    children,
    ...attributes
  } = $props();
</script>

<button
  class="btn-icon {size} preset-outlined-surface-500 active:text-surface-700-300 {className}"
  {disabled}
  {onclick}
  {...attributes}>{@render children()}</button
>
