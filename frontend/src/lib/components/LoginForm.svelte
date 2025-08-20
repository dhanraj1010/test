<script>
  import { goto } from '$app/navigation';
  import { authStore } from '$lib/stores/auth.js';
  import { authApi } from '$lib/api.js';

  let email = '';
  let password = '';
  let realm = '';
  let loading = false;
  let error = '';

  async function handleLogin() {
    if (!email || !password) {
      error = 'Email and password are required';
      return;
    }

    loading = true;
    error = '';

    try {
      const loginData = {
        email,
        password,
        realm: realm || undefined
      };

      const response = await authApi.login(loginData);
      authStore.login(response.data);
      goto('/');
    } catch (err) {
      error = err.response?.data?.message || 'Login failed. Please try again.';
      console.error('Login error:', err);
    } finally {
      loading = false;
    }
  }

  function handleSubmit(event) {
    event.preventDefault();
    handleLogin();
  }
</script>

<form class="mt-8 space-y-6" on:submit={handleSubmit}>
  {#if error}
    <div class="bg-red-100 border border-red-400 text-red-700 px-4 py-3 rounded">
      {error}
    </div>
  {/if}

  <div class="rounded-md shadow-sm -space-y-px">
    <div>
      <label for="realm" class="sr-only">Realm</label>
      <input
        id="realm"
        name="realm"
        type="text"
        bind:value={realm}
        placeholder="Realm (optional - defaults to master)"
        class="relative block w-full px-3 py-2 border border-gray-300 placeholder-gray-500 text-gray-900 rounded-t-md focus:outline-none focus:ring-primary-500 focus:border-primary-500 focus:z-10 sm:text-sm"
      />
    </div>
    <div>
      <label for="email" class="sr-only">Email address</label>
      <input
        id="email"
        name="email"
        type="email"
        autocomplete="email"
        required
        bind:value={email}
        placeholder="Email address"
        class="relative block w-full px-3 py-2 border border-gray-300 placeholder-gray-500 text-gray-900 focus:outline-none focus:ring-primary-500 focus:border-primary-500 focus:z-10 sm:text-sm"
      />
    </div>
    <div>
      <label for="password" class="sr-only">Password</label>
      <input
        id="password"
        name="password"
        type="password"
        autocomplete="current-password"
        required
        bind:value={password}
        placeholder="Password"
        class="relative block w-full px-3 py-2 border border-gray-300 placeholder-gray-500 text-gray-900 rounded-b-md focus:outline-none focus:ring-primary-500 focus:border-primary-500 focus:z-10 sm:text-sm"
      />
    </div>
  </div>

  <div>
    <button
      type="submit"
      disabled={loading}
      class="group relative w-full flex justify-center py-2 px-4 border border-transparent text-sm font-medium rounded-md text-white bg-primary-600 hover:bg-primary-700 focus:outline-none focus:ring-2 focus:ring-offset-2 focus:ring-primary-500 disabled:opacity-50 disabled:cursor-not-allowed"
    >
      {#if loading}
        <div class="animate-spin rounded-full h-4 w-4 border-b-2 border-white mr-2"></div>
        Signing in...
      {:else}
        Sign in
      {/if}
    </button>
  </div>

  <div class="text-center">
    <p class="text-sm text-gray-600">
      Default credentials: admin@gateway.local / admin123
    </p>
  </div>
</form>