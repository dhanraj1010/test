<script>
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { authStore } from '$lib/stores/auth.js';
  import LoginForm from '$lib/components/LoginForm.svelte';

  onMount(() => {
    if ($authStore.isAuthenticated) {
      goto('/');
    }
  });
</script>

<svelte:head>
  <title>Login - API Gateway Admin</title>
</svelte:head>

<div class="min-h-screen flex items-center justify-center bg-gray-50 py-12 px-4 sm:px-6 lg:px-8">
  <div class="max-w-md w-full space-y-8">
    <div>
      <h2 class="mt-6 text-center text-3xl font-extrabold text-gray-900">
        API Gateway Admin
      </h2>
      <p class="mt-2 text-center text-sm text-gray-600">
        Multi-Tenant API Gateway Management System
      </p>
    </div>
    <LoginForm />
  </div>
</div>