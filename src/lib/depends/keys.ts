// src/lib/keys.ts

type depKeyType = `${string}:${string}`;

export const depKeys = {
  profiles: () => 'app:profiles' as depKeyType,
  profile: (profileId: string) => `app:profiles/${profileId}` as depKeyType,
  backups: (profileId: string) => `app:profiles/${profileId}/backups` as depKeyType
};
