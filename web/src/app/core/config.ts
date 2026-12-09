const runtimeApiBaseUrl = (globalThis as { SYSAGUA_API_URL?: string }).SYSAGUA_API_URL;

export const API_BASE_URL =
  runtimeApiBaseUrl && runtimeApiBaseUrl.trim().length > 0
    ? runtimeApiBaseUrl.trim().replace(/\/$/, '')
    : '';
