import { authStore } from '$lib/stores/auth.js';

export async function load() {
  authStore.init();
  return {};
}