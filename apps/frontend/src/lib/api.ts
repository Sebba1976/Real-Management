export interface Product {
  id: string;
  name: string;
  sku: string;
  brand: string | null;
  model_part_number: string | null;
  category: string | null;
  selling_price: number | string;
  currency: string;
  active: boolean;
  version: number;
}

export interface Party {
  id: string;
  display_name: string;
  email: string | null;
  phone: string | null;
  active: boolean;
  version: number;
}

export interface ProductInput { name: string; sku: string; brand?: string; category?: string; selling_price: number; }
export interface PartyInput { display_name: string; email?: string; phone?: string; roles: string[]; }
export interface StockSummary { product_id: string; on_hand: number | string; reserved: number | string; available: number | string; }
export interface RepairJob { id: string; job_number: string; customer_party_id: string; repair_asset_id: string; status: string; priority: string; client_fault: string; estimate: number | string | null; intake_at: string; promised_at: string | null; }
export interface RepairAssetInput { customer_party_id: string; description: string; identifier_type: string; identifier_value?: string; brand?: string; model?: string; intake_condition?: string; accessories?: string; }
export interface RepairJobInput { customer_party_id: string; repair_asset_id: string; client_fault: string; priority: string; promised_at?: string; estimate?: number; }

const baseUrl = (import.meta.env.VITE_API_BASE_URL ?? '').replace(/\/$/, '');
export const apiConfigured = Boolean(baseUrl);

async function request<T>(path: string, init?: RequestInit): Promise<T> {
  const response = await fetch(`${baseUrl}${path}`, { ...init, headers: { 'Content-Type': 'application/json', ...(init?.headers ?? {}) } });
  if (!response.ok) {
    const body = await response.json().catch(() => null) as { error?: string } | null;
    throw new Error(body?.error ?? `API request failed (${response.status})`);
  }
  return await response.json() as T;
}

export const api = {
  listProducts: () => request<Product[]>('/api/v1/products'),
  createProduct: (input: ProductInput) => request<Product>('/api/v1/products', { method: 'POST', body: JSON.stringify(input) }),
  updateProduct: (id: string, input: ProductInput) => request<Product>(`/api/v1/products/${id}`, { method: 'PUT', body: JSON.stringify(input) }),
  archiveProduct: (id: string) => request<{ archived: boolean }>(`/api/v1/products/${id}`, { method: 'DELETE' }),
  stockSummary: (id: string) => request<StockSummary>(`/api/v1/products/${id}/stock`),
  receiveStock: (id: string, quantity: number) => request<unknown>(`/api/v1/products/${id}/stock/receipts`, { method: 'POST', body: JSON.stringify({ quantity, idempotency_key: crypto.randomUUID() }) }),
  listRepairJobs: () => request<RepairJob[]>('/api/v1/repair-jobs'),
  createRepairAsset: (input: RepairAssetInput) => request<{ id: string }>('/api/v1/repair-assets', { method: 'POST', body: JSON.stringify(input) }),
  createRepairJob: (input: RepairJobInput) => request<RepairJob>('/api/v1/repair-jobs', { method: 'POST', body: JSON.stringify(input) }),
  updateJobStatus: (id: string, status: string) => request<RepairJob>(`/api/v1/repair-jobs/${id}/status`, { method: 'POST', body: JSON.stringify({ status }) }),
  listParties: () => request<Party[]>('/api/v1/parties'),
  createParty: (input: PartyInput) => request<Party>('/api/v1/parties', { method: 'POST', body: JSON.stringify(input) }),
  updateParty: (id: string, input: PartyInput) => request<Party>(`/api/v1/parties/${id}`, { method: 'PUT', body: JSON.stringify(input) }),
  archiveParty: (id: string) => request<{ archived: boolean }>(`/api/v1/parties/${id}`, { method: 'DELETE' }),
};
