import type { ProfileSummary } from '$lib/types/profile';
import { invoke } from '@tauri-apps/api/core';
import type { PageLoad } from './profiles/[profileId]/backups/$types';

export const load: PageLoad = async () => {
  const result: ProfileSummary[] = await invoke('get_profile_summaries');
  return {
    summaries: result
  };
};
