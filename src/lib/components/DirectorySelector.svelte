<script lang="ts">
  import { commands, type ErrorResponse } from '$lib/types/bindings';
  import CommonButton from './CommonButton.svelte';

  let { label, id, onError = null, value = $bindable() }: PropType = $props();

  type PropType = {
    label: string;
    id: string;
    value: string;
    onError?: ((err: ErrorResponse) => void) | null;
  };

  async function onclick() {
    const response = await commands.selectDirectory(); //invoke('select_directory');
    if (response.status === 'ok') {
      if (response.data == null) {
        return;
      }
      value = response.data;
    } else {
      onError?.(response.error);
    }
  }
</script>

<div>
  <label for={id} class="label"
    ><span class="muted label-text">{label}</span>
    <div class="gap-form-button flex">
      <input type="text" name={id} {id} bind:value autocomplete="off" class="input" />
      <CommonButton {onclick}>Select</CommonButton>
    </div>
  </label>
</div>
