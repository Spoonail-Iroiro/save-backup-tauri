import { getProvider as getConfirmProvider } from '$lib/components/dialog/ConfirmDialog.svelte';
import type { getProvider as getErrorProvider } from '$lib/components/dialog/ErrorDialog.svelte';

import { createContext } from 'svelte';

export const [getConfirmDialogContext, setConfirmDialogContext] =
  createContext<ReturnType<typeof getConfirmProvider>>();

export const [getErrorDialogContext, setErrorDialogContext] =
  createContext<ReturnType<typeof getErrorProvider>>();
