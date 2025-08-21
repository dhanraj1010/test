
// this file is generated — do not edit it


/// <reference types="@sveltejs/kit" />

/**
 * Environment variables [loaded by Vite](https://vitejs.dev/guide/env-and-mode.html#env-files) from `.env` files and `process.env`. Like [`$env/dynamic/private`](https://kit.svelte.dev/docs/modules#$env-dynamic-private), this module cannot be imported into client-side code. This module only includes variables that _do not_ begin with [`config.kit.env.publicPrefix`](https://kit.svelte.dev/docs/configuration#env) _and do_ start with [`config.kit.env.privatePrefix`](https://kit.svelte.dev/docs/configuration#env) (if configured).
 * 
 * _Unlike_ [`$env/dynamic/private`](https://kit.svelte.dev/docs/modules#$env-dynamic-private), the values exported from this module are statically injected into your bundle at build time, enabling optimisations like dead code elimination.
 * 
 * ```ts
 * import { API_KEY } from '$env/static/private';
 * ```
 * 
 * Note that all environment variables referenced in your code should be declared (for example in an `.env` file), even if they don't have a value until the app is deployed:
 * 
 * ```
 * MY_FEATURE_FLAG=""
 * ```
 * 
 * You can override `.env` values from the command line like so:
 * 
 * ```bash
 * MY_FEATURE_FLAG="enabled" npm run dev
 * ```
 */
declare module '$env/static/private' {
	export const PREVIEW_PROXY_SERVICE_PORT_80_TCP_PROTO: string;
	export const KUBERNETES_SERVICE_PORT: string;
	export const KUBERNETES_PORT: string;
	export const npm_config_version_commit_hooks: string;
	export const npm_config_user_agent: string;
	export const NODE_VERSION: string;
	export const npm_config_bin_links: string;
	export const HOSTNAME: string;
	export const npm_node_execpath: string;
	export const npm_package_devDependencies_vite: string;
	export const npm_config_init_version: string;
	export const SHLVL: string;
	export const HOME: string;
	export const OLDPWD: string;
	export const monitor_polling_interval: string;
	export const PYTHONUNBUFFERED: string;
	export const run_id: string;
	export const PREVIEW_PROXY_SERVICE_PORT_80_TCP: string;
	export const npm_config_init_license: string;
	export const GPG_KEY: string;
	export const YARN_WRAP_OUTPUT: string;
	export const npm_config_version_tag_prefix: string;
	export const PYTHON_SHA256: string;
	export const preview_endpoint: string;
	export const npm_package_devDependencies_typescript: string;
	export const npm_package_devDependencies_tailwindcss: string;
	export const npm_package_scripts_dev: string;
	export const PREVIEW_PROXY_SERVICE_SERVICE_PORT_HTTP: string;
	export const npm_package_type: string;
	export const _: string;
	export const npm_package_devDependencies_autoprefixer: string;
	export const npm_package_private: string;
	export const npm_config_registry: string;
	export const PLUGIN_VENV_PATH: string;
	export const KUBERNETES_PORT_443_TCP_ADDR: string;
	export const npm_package_scripts_start: string;
	export const npm_config_ignore_scripts: string;
	export const npm_package_dependencies_axios: string;
	export const PATH: string;
	export const NODE: string;
	export const NEXT_TELEMETRY_DISABLED: string;
	export const npm_package_name: string;
	export const STRIPE_API_KEY: string;
	export const PREVIEW_PROXY_SERVICE_SERVICE_HOST: string;
	export const PLAYWRIGHT_BROWSERS_PATH: string;
	export const KUBERNETES_PORT_443_TCP_PORT: string;
	export const KUBERNETES_PORT_443_TCP_PROTO: string;
	export const LANG: string;
	export const npm_lifecycle_script: string;
	export const code_server_password: string;
	export const DEBIAN_FRONTEND: string;
	export const npm_package_devDependencies__sveltejs_kit: string;
	export const npm_config_version_git_message: string;
	export const npm_lifecycle_event: string;
	export const npm_package_version: string;
	export const PYTHON_VERSION: string;
	export const npm_config_argv: string;
	export const npm_package_devDependencies_svelte: string;
	export const npm_package_scripts_build: string;
	export const PREVIEW_PROXY_SERVICE_PORT: string;
	export const PREVIEW_PROXY_SERVICE_SERVICE_PORT: string;
	export const npm_config_version_git_tag: string;
	export const npm_config_version_git_sign: string;
	export const KUBERNETES_SERVICE_PORT_HTTPS: string;
	export const KUBERNETES_PORT_443_TCP: string;
	export const npm_config_strict_ssl: string;
	export const VIRTUAL_ENV: string;
	export const PWD: string;
	export const ENABLE_RELOAD: string;
	export const KUBERNETES_SERVICE_HOST: string;
	export const npm_execpath: string;
	export const base_url: string;
	export const PREVIEW_PROXY_SERVICE_PORT_80_TCP_ADDR: string;
	export const npm_package_devDependencies_postcss: string;
	export const npm_package_devDependencies__sveltejs_adapter_auto: string;
	export const npm_config_save_prefix: string;
	export const npm_config_ignore_optional: string;
	export const integration_proxy_url: string;
	export const npm_package_scripts_preview: string;
	export const PIP_NO_INPUT: string;
	export const INIT_CWD: string;
	export const PREVIEW_PROXY_SERVICE_PORT_80_TCP_PORT: string;
	export const NODE_ENV: string;
}

/**
 * Similar to [`$env/static/private`](https://kit.svelte.dev/docs/modules#$env-static-private), except that it only includes environment variables that begin with [`config.kit.env.publicPrefix`](https://kit.svelte.dev/docs/configuration#env) (which defaults to `PUBLIC_`), and can therefore safely be exposed to client-side code.
 * 
 * Values are replaced statically at build time.
 * 
 * ```ts
 * import { PUBLIC_BASE_URL } from '$env/static/public';
 * ```
 */
declare module '$env/static/public' {
	
}

/**
 * This module provides access to runtime environment variables, as defined by the platform you're running on. For example if you're using [`adapter-node`](https://github.com/sveltejs/kit/tree/master/packages/adapter-node) (or running [`vite preview`](https://kit.svelte.dev/docs/cli)), this is equivalent to `process.env`. This module only includes variables that _do not_ begin with [`config.kit.env.publicPrefix`](https://kit.svelte.dev/docs/configuration#env) _and do_ start with [`config.kit.env.privatePrefix`](https://kit.svelte.dev/docs/configuration#env) (if configured).
 * 
 * This module cannot be imported into client-side code.
 * 
 * ```ts
 * import { env } from '$env/dynamic/private';
 * console.log(env.DEPLOYMENT_SPECIFIC_VARIABLE);
 * ```
 * 
 * > In `dev`, `$env/dynamic` always includes environment variables from `.env`. In `prod`, this behavior will depend on your adapter.
 */
declare module '$env/dynamic/private' {
	export const env: {
		PREVIEW_PROXY_SERVICE_PORT_80_TCP_PROTO: string;
		KUBERNETES_SERVICE_PORT: string;
		KUBERNETES_PORT: string;
		npm_config_version_commit_hooks: string;
		npm_config_user_agent: string;
		NODE_VERSION: string;
		npm_config_bin_links: string;
		HOSTNAME: string;
		npm_node_execpath: string;
		npm_package_devDependencies_vite: string;
		npm_config_init_version: string;
		SHLVL: string;
		HOME: string;
		OLDPWD: string;
		monitor_polling_interval: string;
		PYTHONUNBUFFERED: string;
		run_id: string;
		PREVIEW_PROXY_SERVICE_PORT_80_TCP: string;
		npm_config_init_license: string;
		GPG_KEY: string;
		YARN_WRAP_OUTPUT: string;
		npm_config_version_tag_prefix: string;
		PYTHON_SHA256: string;
		preview_endpoint: string;
		npm_package_devDependencies_typescript: string;
		npm_package_devDependencies_tailwindcss: string;
		npm_package_scripts_dev: string;
		PREVIEW_PROXY_SERVICE_SERVICE_PORT_HTTP: string;
		npm_package_type: string;
		_: string;
		npm_package_devDependencies_autoprefixer: string;
		npm_package_private: string;
		npm_config_registry: string;
		PLUGIN_VENV_PATH: string;
		KUBERNETES_PORT_443_TCP_ADDR: string;
		npm_package_scripts_start: string;
		npm_config_ignore_scripts: string;
		npm_package_dependencies_axios: string;
		PATH: string;
		NODE: string;
		NEXT_TELEMETRY_DISABLED: string;
		npm_package_name: string;
		STRIPE_API_KEY: string;
		PREVIEW_PROXY_SERVICE_SERVICE_HOST: string;
		PLAYWRIGHT_BROWSERS_PATH: string;
		KUBERNETES_PORT_443_TCP_PORT: string;
		KUBERNETES_PORT_443_TCP_PROTO: string;
		LANG: string;
		npm_lifecycle_script: string;
		code_server_password: string;
		DEBIAN_FRONTEND: string;
		npm_package_devDependencies__sveltejs_kit: string;
		npm_config_version_git_message: string;
		npm_lifecycle_event: string;
		npm_package_version: string;
		PYTHON_VERSION: string;
		npm_config_argv: string;
		npm_package_devDependencies_svelte: string;
		npm_package_scripts_build: string;
		PREVIEW_PROXY_SERVICE_PORT: string;
		PREVIEW_PROXY_SERVICE_SERVICE_PORT: string;
		npm_config_version_git_tag: string;
		npm_config_version_git_sign: string;
		KUBERNETES_SERVICE_PORT_HTTPS: string;
		KUBERNETES_PORT_443_TCP: string;
		npm_config_strict_ssl: string;
		VIRTUAL_ENV: string;
		PWD: string;
		ENABLE_RELOAD: string;
		KUBERNETES_SERVICE_HOST: string;
		npm_execpath: string;
		base_url: string;
		PREVIEW_PROXY_SERVICE_PORT_80_TCP_ADDR: string;
		npm_package_devDependencies_postcss: string;
		npm_package_devDependencies__sveltejs_adapter_auto: string;
		npm_config_save_prefix: string;
		npm_config_ignore_optional: string;
		integration_proxy_url: string;
		npm_package_scripts_preview: string;
		PIP_NO_INPUT: string;
		INIT_CWD: string;
		PREVIEW_PROXY_SERVICE_PORT_80_TCP_PORT: string;
		NODE_ENV: string;
		[key: `PUBLIC_${string}`]: undefined;
		[key: `${string}`]: string | undefined;
	}
}

/**
 * Similar to [`$env/dynamic/private`](https://kit.svelte.dev/docs/modules#$env-dynamic-private), but only includes variables that begin with [`config.kit.env.publicPrefix`](https://kit.svelte.dev/docs/configuration#env) (which defaults to `PUBLIC_`), and can therefore safely be exposed to client-side code.
 * 
 * Note that public dynamic environment variables must all be sent from the server to the client, causing larger network requests — when possible, use `$env/static/public` instead.
 * 
 * ```ts
 * import { env } from '$env/dynamic/public';
 * console.log(env.PUBLIC_DEPLOYMENT_SPECIFIC_VARIABLE);
 * ```
 */
declare module '$env/dynamic/public' {
	export const env: {
		[key: `PUBLIC_${string}`]: string | undefined;
	}
}
