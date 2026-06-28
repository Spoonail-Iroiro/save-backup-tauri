<script lang="ts">
  let { children } = $props();
</script>

<div class="appshell flex justify-center">
  {@render children()}
</div>

<style>
  .appshell {
  }
</style>
