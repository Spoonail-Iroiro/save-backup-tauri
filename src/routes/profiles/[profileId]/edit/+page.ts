import { commands } from '$lib/types/bindings';
import { error } from '@sveltejs/kit';
import type { PageLoad } from './$types';
export const load: PageLoad = async ({ params }) => {
  const loadedRequest = await commands.getProfileAsUpdateRequest(params.profileId);

  if (loadedRequest == null) {
    throw error(404, 'Profile not found');
  }

  return {
    loadedRequest,
    profileId: params.profileId
  };
};
