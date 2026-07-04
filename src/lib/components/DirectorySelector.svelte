<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import CommonButton from './CommonButton.svelte';

  let { label, id, onError = null, value = $bindable() }: PropType = $props();

  type PropType = {
    label: string;
    id: string;
    value: string;
    onError?: ((err: unknown) => void) | null;
  };

  async function onclick() {
    try {
      const result: string | null = await invoke('select_directory');
      if (result == null) {
        return;
      }
      value = result;
    } catch (err) {
      onError?.(err);
    }
  }
</script>

<div>
  <label for={id}>{label}</label>
  <div class="flex gap-form-button">
    <input type="text" name={id} {id} class="input" bind:value />
    <CommonButton {onclick}>Select</CommonButton>
  </div>
</div>
