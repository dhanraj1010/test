import axios from 'axios';

const API_BASE_URL = 'https://54d34e0b-b059-4486-a172-62be07f962f9.preview.emergentagent.com';

// Create axios instance
const api = axios.create({
  baseURL: API_BASE_URL,
  headers: {
    'Content-Type': 'application/json',
  },
});

// Add request interceptor to include auth token
api.interceptors.request.use(
  (config) => {
    if (typeof localStorage !== 'undefined') {
      const token = localStorage.getItem('authToken');
      if (token) {
        config.headers.Authorization = `Bearer ${token}`;
      }
    }
    return config;
  },
  (error) => Promise.reject(error)
);

// Add response interceptor for error handling
api.interceptors.response.use(
  (response) => response,
  (error) => {
    if (error.response?.status === 401) {
      // Token expired or invalid
      if (typeof localStorage !== 'undefined') {
        localStorage.removeItem('authToken');
        localStorage.removeItem('refreshToken');
        localStorage.removeItem('user');
        localStorage.removeItem('realm');
      }
      window.location.href = '/login';
    }
    return Promise.reject(error);
  }
);

// Auth API
export const authApi = {
  login: (credentials) => api.post('/api/auth/login', credentials),
  register: (userData) => api.post('/api/auth/register', userData),
  logout: () => api.post('/api/auth/logout'),
  refreshToken: (refreshToken) => api.post('/api/auth/refresh', { refresh_token: refreshToken })
};

// Realms API
export const realmsApi = {
  getAll: () => api.get('/api/realms'),
  getById: (id) => api.get(`/api/realms/${id}`),
  create: (realm) => api.post('/api/realms', realm),
  update: (id, realm) => api.put(`/api/realms/${id}`, realm),
  delete: (id) => api.delete(`/api/realms/${id}`),
  switch: (id) => api.post(`/api/realms/${id}/switch`)
};

// Clients API
export const clientsApi = {
  getAll: (realmId) => api.get(`/api/realms/${realmId}/clients`),
  getById: (realmId, clientId) => api.get(`/api/realms/${realmId}/clients/${clientId}`),
  create: (realmId, client) => api.post(`/api/realms/${realmId}/clients`, client),
  update: (realmId, clientId, client) => api.put(`/api/realms/${realmId}/clients/${clientId}`, client),
  delete: (realmId, clientId) => api.delete(`/api/realms/${realmId}/clients/${clientId}`)
};

// Users API
export const usersApi = {
  getAll: (realmId) => api.get(`/api/realms/${realmId}/users`),
  getById: (realmId, userId) => api.get(`/api/realms/${realmId}/users/${userId}`),
  create: (realmId, user) => api.post(`/app/realms/${realmId}/users`, user),
  update: (realmId, userId, user) => api.put(`/api/realms/${realmId}/users/${userId}`, user),
  delete: (realmId, userId) => api.delete(`/api/realms/${realmId}/users/${userId}`)
};

// Roles API
export const rolesApi = {
  getAll: (realmId) => api.get(`/api/realms/${realmId}/roles`),
  getById: (realmId, roleId) => api.get(`/api/realms/${realmId}/roles/${roleId}`),
  create: (realmId, role) => api.post(`/api/realms/${realmId}/roles`, role),
  update: (realmId, roleId, role) => api.put(`/api/realms/${realmId}/roles/${roleId}`, role),
  delete: (realmId, roleId) => api.delete(`/api/realms/${realmId}/roles/${roleId}`),
  getUserRoles: (realmId, userId) => api.get(`/api/realms/${realmId}/users/${userId}/roles`),
  assignToUser: (realmId, userId, roleId) => api.post(`/api/realms/${realmId}/users/${userId}/roles`, { role_id: roleId }),
  removeFromUser: (realmId, userId, roleId) => api.delete(`/api/realms/${realmId}/users/${userId}/roles/${roleId}`)
};

// API Keys API
export const apiKeysApi = {
  getAll: (realmId) => api.get(`/api/realms/${realmId}/api-keys`),
  getById: (realmId, keyId) => api.get(`/api/realms/${realmId}/api-keys/${keyId}`),
  create: (realmId, apiKey) => api.post(`/api/realms/${realmId}/api-keys`, apiKey),
  update: (realmId, keyId, apiKey) => api.put(`/api/realms/${realmId}/api-keys/${keyId}`, apiKey),
  delete: (realmId, keyId) => api.delete(`/api/realms/${realmId}/api-keys/${keyId}`)
};

// Health API
export const healthApi = {
  check: () => api.get('/health')
};

// Metrics API  
export const metricsApi = {
  get: () => api.get('/metrics')
};

export default api;