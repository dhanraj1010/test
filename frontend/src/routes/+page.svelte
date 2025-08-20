<script>
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { authStore } from '$lib/stores/auth.js';
  import Dashboard from '$lib/components/Dashboard.svelte';

  onMount(() => {
    if (!$authStore.isAuthenticated) {
      goto('/login');
    }
  });
</script>

<svelte:head>
  <title>Dashboard - API Gateway Admin</title>
</svelte:head>

{#if $authStore.isAuthenticated}
  <Dashboard />
{:else}
  <div class="flex items-center justify-center h-screen">
    <div class="animate-spin rounded-full h-32 w-32 border-b-2 border-primary-600"></div>
  </div>
{/if}