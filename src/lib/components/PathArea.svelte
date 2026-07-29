<script lang="ts">
  let { children } = $props();
</script>

<p class="overflow-hidden text-sm">
  {@render children()}
</p>
