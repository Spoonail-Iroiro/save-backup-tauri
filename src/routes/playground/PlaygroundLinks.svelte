<script lang="ts">
  import { resolve } from '$app/paths';
</script>

<hr class="hr" />
<div class="flex flex-col">
  <p class="muted font-medium">Playground Links</p>
  <a href={resolve('/playground')} class="anchor">Top</a>
  <a href={resolve('/playground/log1')} class="anchor">log1</a>
  <a href={resolve('/playground/log2')} class="anchor">log2</a>
  <a href={resolve('/')} class="mt-2 anchor">Back to Home</a>
</div>
