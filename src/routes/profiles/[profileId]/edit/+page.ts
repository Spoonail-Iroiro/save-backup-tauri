import { commands } from '$lib/types/bindings';
import { error } from '@sveltejs/kit';
import type { PageLoad } from './$types';
export const load: PageLoad = async ({ params }) => {
  const profile = await commands.getProfile(params.profileId);

  if (profile == null) {
    throw error(404, 'Profile not found');
  }

  return {
    profile,
    profileId: params.profileId
  };
};
