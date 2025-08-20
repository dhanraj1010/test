<script>
  import '../app.css';
  import { page } from '$app/stores';
  import { authStore } from '$lib/stores/auth.js';
  import Sidebar from '$lib/components/Sidebar.svelte';
  import Header from '$lib/components/Header.svelte';

  $: isLoginPage = $page.url.pathname === '/login';
</script>

{#if !isLoginPage && $authStore.isAuthenticated}
  <div class="flex h-screen bg-gray-100">
    <Sidebar />
    <div class="flex-1 flex flex-col overflow-hidden">
      <Header />
      <main class="flex-1 overflow-x-hidden overflow-y-auto bg-gray-50 p-6">
        <slot />
      </main>
    </div>
  </div>
{:else}
  <div class="min-h-screen bg-gray-50">
    <slot />
  </div>
{/if}