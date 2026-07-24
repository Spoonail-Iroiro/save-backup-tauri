<script lang="ts">
  import { Dialog, Portal } from '@skeletonlabs/skeleton-svelte';
  let { open = $bindable() } = $props();
</script>

<Dialog
  {open}
  onOpenChange={(e) => {
    open = e.open;
  }}
  closeOnInteractOutside={false}
  closeOnEscape={false}
>
  <Portal>
    <Dialog.Backdrop class="fixed inset-0 z-50 bg-surface-50-950/60" />
    <Dialog.Positioner>
      <Dialog.Content class="sr-only">
        <Dialog.Title class="">Processing...</Dialog.Title>
        <Dialog.Description></Dialog.Description>
      </Dialog.Content>
    </Dialog.Positioner>
  </Portal>
</Dialog>
