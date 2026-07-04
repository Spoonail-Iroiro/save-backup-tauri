import { commands } from '$lib/types/bindings';
import type { PageLoad } from './profiles/[profileId]/backups/$types';

export const load: PageLoad = async () => {
  const result = await commands.getProfileSummaries(); //await invoke('get_profile_summaries');
  return {
    summaries: result
  };
};
