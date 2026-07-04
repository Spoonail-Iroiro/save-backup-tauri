<script module>
  export type ButtonSpec = {
    id: string;
    display?: string;
    className?: string;
  };
  export type PropType = {
    title: string;
    buttons: ButtonSpec[];
    onAnswer: (buttonId: string) => void;
    // bindable
    open: boolean;
    // snippet
    children: Snippet;
  };
</script>

<script lang="ts">
  import { Dialog, Portal } from '@skeletonlabs/skeleton-svelte';
  import type { Snippet } from 'svelte';

  let { title, buttons, onAnswer, open = $bindable(), children }: PropType = $props();

  const className =
    'transition transition-discrete opacity-0 starting:data-[state=open]:opacity-0 data-[state=open]:opacity-100';

  function isCloseButton(button: ButtonSpec) {
    return button.id.toLowerCase() === 'close';
  }
</script>

<Dialog {open} onOpenChange={(e) => (open = e.open)} closeOnInteractOutside={false}>
  <Portal>
    <Dialog.Backdrop class="fixed inset-0 z-50 bg-surface-50-950/60" />
    <Dialog.Positioner class="fixed inset-0 z-50 flex justify-center items-center">
      <Dialog.Content
        class="bg-surface-100-900 min-w-3xs max-w-lg p-4 flex flex-col gap-4 shadow-md {className}"
      >
        <div class="flex flex-col vgap-contents">
          <Dialog.Title class="text-xl font-bold">{title}</Dialog.Title>
          <Dialog.Description>{@render children()}</Dialog.Description>
        </div>
        <footer class="flex flex-row justify-end gap-2">
          {#each buttons as button, i (i)}
            {#if isCloseButton(button)}
              <Dialog.CloseTrigger
                class={['btn', button.className ?? 'preset-outlined-surface-500']}
                >{button.display ?? button.id}</Dialog.CloseTrigger
              >
            {:else}
              <button
                onclick={(e) => {
                  e.preventDefault();
                  open = false;
                  onAnswer(button.id);
                }}
                class={['btn', button.className ?? 'preset-outlined-surface-500']}
                >{button.display ?? button.id}</button
              >
            {/if}
          {/each}
        </footer>
      </Dialog.Content>
    </Dialog.Positioner>
  </Portal>
</Dialog>
