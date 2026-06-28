<script lang="ts">
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import AppShell from '$lib/components/AppShell.svelte';
  import CommonButton from '$lib/components/CommonButton.svelte';
</script>

<AppShell>
  <main class="bg-layer1 w-1/2 h-dvh p-main-container flex flex-col vgap-contents">
    <div class="flex flex-row">
      <button class="btn btn-sm preset-outlined-error-500" onclick={() => goto(resolve('/'))}
        >Cancel (discard changes)</button
      >
    </div>
    <div>
      <label for="source">Source</label>
      <div class="flex gap-form-button">
        <input type="text" name="source" id="source" class="input" />
        <CommonButton>Select</CommonButton>
      </div>
    </div>
    <div>
      <label for="destination">Destination</label>
      <div class="flex gap-form-button">
        <input type="text" name="destination" id="destination" class="input" />
        <CommonButton>Select</CommonButton>
      </div>
    </div>
    <hr class="hr" />
    <div class="flex flex-row justify-end hgap-common">
      <CommonButton>Update</CommonButton>
      <!-- <CommonButton>Cancel</CommonButton> -->
    </div>
  </main>
</AppShell>

<style>
</style>
