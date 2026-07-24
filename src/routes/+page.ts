import { commands } from '$lib/types/bindings';
import { by, compare, desc } from '$lib/util/sort';
import type { PageLoad } from './profiles/[profileId]/backups/$types';

export const load: PageLoad = async () => {
  const result = await commands.getProfileSummaries(); //await invoke('get_profile_summaries');
  result.sort(
    compare(
      desc(by((p) => BigInt(p.last_used_at))),
      by((p) => p.name),
      by((p) => p.id)
    )
  );
  return {
    summaries: result
  };
};
