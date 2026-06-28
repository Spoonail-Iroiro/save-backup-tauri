<script lang="ts">
  let { onclick = null, children, size = 'btn-base' } = $props();
</script>

<button class="btn {size} preset-outlined-surface-500 active:text-surface-700-300" {onclick}
  >{@render children()}</button
>
