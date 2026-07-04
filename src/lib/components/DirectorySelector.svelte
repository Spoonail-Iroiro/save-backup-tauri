<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import CommonButton from './CommonButton.svelte';

  let { label, id, value = $bindable() } = $props();

  async function onclick() {
    const result = await invoke('select_directory');
    console.log(result);
  }
</script>

<div>
  <label for={id}>{label}</label>
  <div class="flex gap-form-button">
    <input type="text" name={id} {id} class="input" bind:value />
    <CommonButton {onclick}>Select</CommonButton>
  </div>
</div>
