import type { Profile } from '$lib/types/profile';

const profileNames = [
  'Minecraft Survival',
  'Minecraft Creative',
  'Steam Save Backup',
  'Windows Documents',
  'Photos Archive 01',
  'NAS Weekly Backup',
  'Development Files',
  'Portable SSD Games',
  'Temporary Profile',
  'Experimental Setup',
  'Minecraft Survival',
  'Minecraft Creative',
  'Steam Save Backup',
  'Windows Documents',
  'Photos Archive 01',
  'NAS Weekly Backup',
  'Development Files',
  'Portable SSD Games',
  'Temporary Profile',
  'Experimental Setup',
  'Minecraft Survival',
  'Minecraft Creative',
  'Steam Save Backup',
  'Windows Documents',
  'Photos Archive 01',
  'NAS Weekly Backup',
  'Development Files',
  'Portable SSD Games',
  'Temporary Profile',
  'Experimental Setup'
];

function choices<T>(arr: T[], amount: number): T[] {
  const rtn: T[] = [];

  for (let i = 0; i < amount; i++) {
    const choice = Math.floor(Math.random() * arr.length);
    rtn.push(arr[choice]);
  }

  return rtn;
}

function range(start: number, end: number): number[] {
  const len = end - start;
  const arr: number[] = Array(len);
  for (let i = 0; i < arr.length; i++) {
    arr[i] = start + i;
  }
  return arr;
}

function randInt(start: number, end: number): number {
  return Math.floor(start + Math.random() * (end - start));
}

export function getProfileNames(amount: number): string[] {
  return choices(profileNames, amount);
}

function getDummyUuids(amount: number): string[] {
  const rtn = range(0, amount).map((_) => `${randInt(0, 100000)}`);

  return rtn;
}

export function getProfiles(amount: number): Profile[] {
  const ids = getDummyUuids(amount);
  const names = choices(profileNames, amount);

  const rtn: Profile[] = [];

  for (let i = 0; i < amount; ++i) {
    rtn.push({
      id: ids[i],
      name: names[i],
      createdAt: randInt(1000, 800000)
    });
  }

  return rtn;
}

function dateTestString(): string {
  const year = randInt(2024, 2024 + 3);
  const month = randInt(1, 1 + 12)
    .toString()
    .padStart(2, '0');
  const day = randInt(1, 1 + 31)
    .toString()
    .padStart(2, '0');
  const hour = randInt(0, 24).toString().padStart(2, '0');
  const min = randInt(0, 60).toString().padStart(2, '0');
  const sec = randInt(0, 60).toString().padStart(2, '0');

  return `${year}${month}${day}${hour}${min}${sec}`;
}

export function getBackups(amount: number): { name: string }[] {
  const rtn = range(0, amount).map((i) => {
    const zfilled = i.toString().padStart(4, '0');
    let gameTagPart = '';
    if (Math.random() < 0.4) {
      gameTagPart = '__' + choices(profileNames, 1)[0].replace(' ', '').toLowerCase();
    }
    const elem = `Save__${zfilled}__${dateTestString()}${gameTagPart}`;
    return { name: elem };
  });

  return rtn;
}
