<script lang="ts">
  import AppShell from '$lib/components/AppShell.svelte';
  import CommonButton from '$lib/components/CommonButton.svelte';
  import DialogBase, { type ButtonSpec } from '$lib/components/dialog/DialogBase.svelte';
  import { commands } from '$lib/types/bindings';

  type ButtonType = 'OK' | 'Cancel';

  let title = $state('Foo');
  let open = $state(false);
  let answer: ButtonType = $state('Cancel');

  let buttons: ButtonSpec<ButtonType>[] = [
    {
      id: 'OK'
    },
    {
      id: 'Cancel',
      isDefault: true
    }
  ];

  async function onTestError() {
    const result = await commands.errorCmdSample();
    console.log(result);
  }
</script>

<AppShell>
  <main class="bg-layer1 w-1/2 h-dvh p-main-container flex flex-col vgap-contents">
    <DialogBase {title} bind:open {buttons} onAnswer={(bt) => (answer = bt)}
      >Confirm dialog</DialogBase
    >
    <CommonButton onclick={() => (open = true)}>Open</CommonButton>
    <p>{answer}</p>
    <CommonButton onclick={onTestError}>Test error</CommonButton>
  </main>
</AppShell>
