import type { CreateProfileState } from './routes/profiles/new/+page.svelte';

declare global {
  namespace App {
    // interface Error {}
    // interface Locals {}
    // interface PageData {}
    interface PageState {
      createProfileState?: CreateProfileState;
    }
    // interface Platform {}
  }
}

export {};
