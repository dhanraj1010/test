import { writable } from 'svelte/store';
import { browser } from '$app/environment';

// Auth store
function createAuthStore() {
  const initialState = {
    isAuthenticated: false,
    user: null,
    realm: null,
    token: null
  };

  const { subscribe, set, update } = writable(initialState);

  return {
    subscribe,
    login: (loginResponse) => {
      const authData = {
        isAuthenticated: true,
        user: loginResponse.user,
        realm: loginResponse.realm,
        token: loginResponse.access_token
      };
      
      set(authData);
      
      if (browser) {
        localStorage.setItem('authToken', loginResponse.access_token);
        localStorage.setItem('refreshToken', loginResponse.refresh_token);
        localStorage.setItem('user', JSON.stringify(loginResponse.user));
        localStorage.setItem('realm', JSON.stringify(loginResponse.realm));
      }
    },
    logout: () => {
      set(initialState);
      
      if (browser) {
        localStorage.removeItem('authToken');
        localStorage.removeItem('refreshToken');
        localStorage.removeItem('user');
        localStorage.removeItem('realm');
      }
    },
    init: () => {
      if (browser) {
        const token = localStorage.getItem('authToken');
        const user = localStorage.getItem('user');
        const realm = localStorage.getItem('realm');
        
        if (token && user && realm) {
          set({
            isAuthenticated: true,
            user: JSON.parse(user),
            realm: JSON.parse(realm),
            token
          });
        }
      }
    },
    switchRealm: (newRealm) => {
      update(state => ({
        ...state,
        realm: newRealm
      }));
      
      if (browser) {
        localStorage.setItem('realm', JSON.stringify(newRealm));
      }
    }
  };
}

export const authStore = createAuthStore();