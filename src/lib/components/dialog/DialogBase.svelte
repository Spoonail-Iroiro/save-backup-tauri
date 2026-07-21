<script module>
  export type ButtonSpec<T> = {
    id: T;
    display?: string;
    className?: string;
    isDefault?: boolean;
  };
  export type PropType<T> = {
    title: Snippet;
    buttons: ButtonSpec<T>[];
    onAnswer: (buttonId: T) => void;
    // bindable
    open: boolean;
    // snippet
    children: Snippet;
  };
</script>

<script lang="ts" generics="T extends string">
  import { Dialog, Portal } from '@skeletonlabs/skeleton-svelte';
  import type { Snippet } from 'svelte';

  let { title, buttons, onAnswer, open = $bindable(), children }: PropType<T> = $props();

  let defaultAnswer = $derived.by(() => {
    const d = buttons.find((v) => v.isDefault === true);
    return d ?? buttons[0];
  });

  // To call onAnswer only once, and only after dialog opened and then closed, it can hold null, means no answer to respond exists
  let answer: T | null = $state(null);

  $effect(() => {
    return open ? onOpenLocal() : onCloseLocal();
  });

  function initAnswer() {
    answer = defaultAnswer.id;
  }

  function emptyAnswer() {
    answer = null;
  }

  function onOpenLocal() {
    initAnswer();
  }

  function onButtonsClicked(bt: T) {
    answer = bt;
  }

  function onCloseLocal() {
    if (answer != null) {
      onAnswer(answer);
    }
    emptyAnswer();
  }

  const className =
    'transition transition-discrete opacity-0 starting:data-[state=open]:opacity-0 data-[state=open]:opacity-100';
</script>

<Dialog
  {open}
  onOpenChange={(e) => {
    open = e.open;
  }}
  closeOnInteractOutside={false}
>
  <Portal>
    <Dialog.Backdrop class="fixed inset-0 z-50 bg-surface-50-950/60" />
    <Dialog.Positioner class="fixed inset-0 z-50 flex justify-center items-center">
      <Dialog.Content
        class="bg-layer1 min-w-3xs max-w-lg p-4 flex flex-col gap-4 shadow-md {className}"
      >
        <div class="flex flex-col vgap-contents">
          <Dialog.Title class="text-xl font-bold">{@render title()}</Dialog.Title>
          <Dialog.Description class="whitespace-pre-line">{@render children()}</Dialog.Description>
        </div>
        <footer class="flex flex-row justify-end gap-2">
          {#each buttons as button, i (i)}
            <button
              onclick={(e) => {
                e.preventDefault();
                onButtonsClicked(button.id);
                open = false;
              }}
              class={['btn', button.className ?? 'preset-outlined-surface-500']}
              >{button.display ?? button.id}</button
            >
          {/each}
        </footer>
      </Dialog.Content>
    </Dialog.Positioner>
  </Portal>
</Dialog>
