import { commands } from '$lib/types/bindings';
import type { PageLoad } from '../profiles/[profileId]/backups/$types';

export const load: PageLoad = async () => {
  const summaries = await commands.getProfileSummaries();

  return {
    summaries
  };
};
