<script lang="ts">
  let { onclick = null, size = 'btn-base', disabled = false, children } = $props();
</script>

<button
  class="btn {size} preset-outlined-surface-500 active:text-surface-700-300"
  {disabled}
  {onclick}>{@render children()}</button
>
