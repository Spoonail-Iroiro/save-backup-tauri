<script lang="ts">
  import { Dialog, Portal } from '@skeletonlabs/skeleton-svelte';
  import type { Snippet } from 'svelte';

  let { title, open = $bindable(), children }: PropType = $props();

  type PropType = {
    title: string;
    open: boolean;
    children: Snippet;
  };

  const className =
    'transition transition-discrete opacity-0 starting:data-[state=open]:opacity-0 data-[state=open]:opacity-100';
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
        <footer class="flex flex-row justify-end">
          <Dialog.CloseTrigger class="btn preset-outlined-surface-500">Close</Dialog.CloseTrigger>
        </footer>
      </Dialog.Content>
    </Dialog.Positioner>
  </Portal>
</Dialog>
