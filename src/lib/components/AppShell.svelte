<script lang="ts">
  let { children } = $props();
</script>

<div class="bg-layer0 flex justify-center items-center h-dvh overflow-y-hidden">
  {@render children()}
</div>
