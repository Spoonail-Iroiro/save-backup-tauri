import { invoke } from '@tauri-apps/api/core';
import type { PageLoad } from '../profiles/[profileId]/backups/$types';
import type { ProfileSummary } from '$lib/types/profile';

export const load: PageLoad = async () => {
  const summaries: ProfileSummary[] = await invoke('get_profile_summaries');

  return {
    summaries
  };
};
