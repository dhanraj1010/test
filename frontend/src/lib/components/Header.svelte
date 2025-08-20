<script>
  import { authStore } from '$lib/stores/auth.js';
  import { goto } from '$app/navigation';

  function handleLogout() {
    authStore.logout();
    goto('/login');
  }
</script>

<header class="bg-white shadow-sm border-b border-gray-200">
  <div class="flex items-center justify-between px-6 py-4">
    <div class="flex items-center">
      <h1 class="text-xl font-semibold text-gray-900">
        API Gateway Admin
      </h1>
      {#if $authStore.realm}
        <div class="ml-4 px-3 py-1 bg-primary-100 text-primary-800 text-sm rounded-full">
          {$authStore.realm.display_name}
        </div>
      {/if}
    </div>

    <div class="flex items-center space-x-4">
      {#if $authStore.user}
        <div class="flex items-center space-x-3">
          <div class="text-right">
            <p class="text-sm font-medium text-gray-900">
              {$authStore.user.first_name || $authStore.user.username}
            </p>
            <p class="text-xs text-gray-500">
              {$authStore.user.email}
            </p>
          </div>
          <div class="h-8 w-8 bg-primary-500 rounded-full flex items-center justify-center">
            <span class="text-white text-sm font-medium">
              {($authStore.user.first_name || $authStore.user.username).charAt(0).toUpperCase()}
            </span>
          </div>
        </div>
      {/if}

      <button
        on:click={handleLogout}
        class="text-gray-500 hover:text-gray-700 px-3 py-2 text-sm font-medium"
      >
        Sign out
      </button>
    </div>
  </div>
</header>