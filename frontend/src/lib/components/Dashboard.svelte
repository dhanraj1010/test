<script>
  import { onMount } from 'svelte';
  import { authStore } from '$lib/stores/auth.js';
  import { healthApi } from '$lib/api.js';

  let healthStatus = null;
  let loading = true;

  onMount(async () => {
    try {
      const response = await healthApi.check();
      healthStatus = response.data;
    } catch (error) {
      console.error('Failed to fetch health status:', error);
      healthStatus = { status: 'error', message: 'Failed to connect to backend' };
    } finally {
      loading = false;
    }
  });

  const stats = [
    { name: 'Total API Calls', value: '1,234', change: '+12%', changeType: 'positive' },
    { name: 'Active Clients', value: '8', change: '+2', changeType: 'positive' },
    { name: 'Users', value: '23', change: '+3', changeType: 'positive' },
    { name: 'Avg Response Time', value: '142ms', change: '-5ms', changeType: 'positive' },
  ];
</script>

<div class="space-y-6">
  <!-- Welcome Section -->
  <div class="bg-gradient-to-r from-primary-600 to-primary-700 rounded-lg shadow-sm">
    <div class="px-6 py-8 text-white">
      <h1 class="text-2xl font-bold">
        Welcome back, {$authStore.user?.first_name || $authStore.user?.username}!
      </h1>
      <p class="mt-2 text-primary-100">
        Managing realm: <span class="font-semibold">{$authStore.realm?.display_name}</span>
      </p>
    </div>
  </div>

  <!-- System Health -->
  <div class="bg-white rounded-lg shadow-sm border border-gray-200 p-6">
    <h2 class="text-lg font-semibold text-gray-900 mb-4">System Health</h2>
    {#if loading}
      <div class="flex items-center justify-center h-20">
        <div class="animate-spin rounded-full h-8 w-8 border-b-2 border-primary-600"></div>
      </div>
    {:else if healthStatus}
      <div class="grid grid-cols-1 md:grid-cols-3 gap-4">
        <div class="flex items-center">
          <div class="flex-shrink-0">
            <div class="w-3 h-3 rounded-full {healthStatus.status === 'healthy' ? 'bg-green-500' : 'bg-red-500'}"></div>
          </div>
          <div class="ml-3">
            <p class="text-sm font-medium text-gray-900">API Gateway</p>
            <p class="text-xs text-gray-500 capitalize">{healthStatus.status}</p>
          </div>
        </div>

        <div class="flex items-center">
          <div class="flex-shrink-0">
            <div class="w-3 h-3 rounded-full {healthStatus.database === 'healthy' ? 'bg-green-500' : 'bg-red-500'}"></div>
          </div>
          <div class="ml-3">
            <p class="text-sm font-medium text-gray-900">Database</p>
            <p class="text-xs text-gray-500 capitalize">{healthStatus.database}</p>
          </div>
        </div>

        <div class="flex items-center">
          <div class="flex-shrink-0">
            <div class="w-3 h-3 rounded-full {healthStatus.redis === 'healthy' ? 'bg-green-500' : 'bg-red-500'}"></div>
          </div>
          <div class="ml-3">
            <p class="text-sm font-medium text-gray-900">Redis Cache</p>
            <p class="text-xs text-gray-500 capitalize">{healthStatus.redis}</p>
          </div>
        </div>
      </div>
    {/if}
  </div>

  <!-- Stats Grid -->
  <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-6">
    {#each stats as stat}
      <div class="bg-white rounded-lg shadow-sm border border-gray-200 p-6">
        <div class="flex items-center justify-between">
          <div>
            <p class="text-sm font-medium text-gray-600">{stat.name}</p>
            <p class="text-2xl font-bold text-gray-900">{stat.value}</p>
          </div>
          <div class="text-sm {stat.changeType === 'positive' ? 'text-green-600' : 'text-red-600'}">
            {stat.change}
          </div>
        </div>
      </div>
    {/each}
  </div>

  <!-- Quick Actions -->
  <div class="bg-white rounded-lg shadow-sm border border-gray-200 p-6">
    <h2 class="text-lg font-semibold text-gray-900 mb-4">Quick Actions</h2>
    <div class="grid grid-cols-1 md:grid-cols-3 gap-4">
      <a
        href="/clients"
        class="flex items-center p-4 bg-gray-50 rounded-lg hover:bg-gray-100 transition-colors duration-150"
      >
        <div class="flex-shrink-0">
          <svg class="w-6 h-6 text-primary-600" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 6v6m0 0v6m0-6h6m-6 0H6"/>
          </svg>
        </div>
        <div class="ml-3">
          <p class="text-sm font-medium text-gray-900">Create OAuth Client</p>
          <p class="text-xs text-gray-500">Add a new OAuth2 client</p>
        </div>
      </a>

      <a
        href="/api-keys"
        class="flex items-center p-4 bg-gray-50 rounded-lg hover:bg-gray-100 transition-colors duration-150"
      >
        <div class="flex-shrink-0">
          <svg class="w-6 h-6 text-primary-600" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15 7a2 2 0 012 2m4 0a6 6 0 01-7.743 5.743L11 17H9v2H7v2H4a1 1 0 01-1-1v-2.586a1 1 0 01.293-.707l5.964-5.964A6 6 0 1121 9z"/>
          </svg>
        </div>
        <div class="ml-3">
          <p class="text-sm font-medium text-gray-900">Generate API Key</p>
          <p class="text-xs text-gray-500">Create a new API key</p>
        </div>
      </a>

      <a
        href="/users"
        class="flex items-center p-4 bg-gray-50 rounded-lg hover:bg-gray-100 transition-colors duration-150"
      >
        <div class="flex-shrink-0">
          <svg class="w-6 h-6 text-primary-600" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M18 9v3m0 0v3m0-3h3m-3 0h-3m-2-5a4 4 0 11-8 0 4 4 0 018 0zM3 20a6 6 0 0112 0v1H3v-1z"/>
          </svg>
        </div>
        <div class="ml-3">
          <p class="text-sm font-medium text-gray-900">Add User</p>
          <p class="text-xs text-gray-500">Create a new user account</p>
        </div>
      </a>
    </div>
  </div>
</div>