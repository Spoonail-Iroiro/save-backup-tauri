<script lang="ts">
  let { children } = $props();
</script>

<div class="bg-layer0 flex h-dvh items-center justify-center overflow-y-hidden">
  {@render children()}
</div>
