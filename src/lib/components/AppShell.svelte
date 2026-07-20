<script lang="ts">
  let { children } = $props();
</script>

<div class="appshell flex justify-center items-center h-dvh overflow-y-hidden">
  {@render children()}
</div>
