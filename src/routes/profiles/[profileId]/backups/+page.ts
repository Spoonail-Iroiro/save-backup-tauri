import { depKeys } from '$lib/depends/keys';
import { commands } from '$lib/types/bindings';
import { error } from '@sveltejs/kit';
import type { PageLoad } from './$types';

async function getBackupNames(profileId: string) {
  const result = await commands.listBackupNames(profileId);

  if (result.status === 'error') {
    throw error(404, result.error.message);
  }

  return result.data;
}

export const load: PageLoad = async ({ params, depends }) => {
  depends(depKeys.profile(params.profileId));
  depends(depKeys.backups(params.profileId));
  const profile = await commands.getProfile(params.profileId);
  const backupNames = await getBackupNames(params.profileId);
  const result = await commands.updateLastUsed(params.profileId);
  if (result.status === 'error') {
    throw error(404, result.error.message);
  }

  return {
    profile,
    backupNames
  };
};
