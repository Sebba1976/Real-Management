import { invoke } from '@tauri-apps/api/core';

export interface Product { id: string; name: string; sku: string; brand: string | null; model_part_number: string | null; category: string | null; selling_price: number | string; currency: string; active: boolean | number; version: number; }
export interface Party { id: string; display_name: string; email: string | null; phone: string | null; active: boolean | number; version: number; }
export interface ProductInput { name: string; sku: string; brand?: string; category?: string; selling_price: number; }
export interface PartyInput { display_name: string; email?: string; phone?: string; roles: string[]; }
export interface StockSummary { product_id: string; on_hand: number | string; reserved: number | string; available: number | string; }
export interface StockMovement { id: string; product_id: string; movement_type: string; quantity: number | string; location: string; unit_cost: number | string | null; source_reference: string | null; idempotency_key: string; created_at: string; }
export interface StockReservation { id: string; product_id: string; quantity: number | string; location: string; purpose: string; status: string; source_reference: string | null; created_at: string; updated_at: string; }
export interface ReservationInput { quantity: number; location?: string; purpose: string; source_reference?: string; }
export interface IssueInput { quantity: number; reservation_id?: string; location?: string; source_reference?: string; idempotency_key: string; }
export interface RepairJob { id: string; job_number: string; customer_party_id: string; repair_asset_id: string; status: string; priority: string; client_fault: string; estimate: number | string | null; intake_at: string; promised_at: string | null; }
export interface RepairAssetInput { customer_party_id: string; description: string; identifier_type: string; identifier_value?: string; brand?: string; model?: string; }
export interface RepairJobInput { customer_party_id: string; repair_asset_id: string; client_fault: string; priority: string; promised_at?: string; estimate?: number; }
export interface BusinessSettings { businessName: string; legalName: string; tradingName: string; abn: string; email: string; phone: string; address: string; currency: string; timezone: string; defaultTaxCode: string; defaultTaxRate: string; logoDataUrl?: string | null; }
export interface ProductPhoto { id: string; product_id: string; data_url: string; caption: string | null; primary_photo: boolean | number; publication_approved: boolean | number; created_at: string; }
export interface ProductPhotoInput { data_url: string; caption?: string; primary_photo: boolean; }
export interface RefurbishmentJob { id: string; job_number: string; product_id: string; status: string; priority: string; fault: string; estimate: number | string | null; internal_notes: string | null; intake_at: string; version: number; updated_at: string; }
export interface RefurbishmentJobInput { product_id: string; fault: string; priority: string; estimate?: number; internal_notes?: string; }
export interface PurchaseOrder { id: string; order_number: string; supplier_party_id: string; order_date: string; status: string; currency: string; notes: string | null; version: number; created_at: string; updated_at: string; }
export interface PurchaseOrderLine { id: string; purchase_order_id: string; product_id: string; description: string; supplier_item_number: string | null; quantity: number | string; unit_cost: number | string; tax_rate: number | string; received_quantity: number | string; created_at: string; }
export interface PurchaseOrderDetail extends PurchaseOrder { lines: PurchaseOrderLine[]; }
export interface PurchaseOrderInput { supplier_party_id: string; currency?: string; notes?: string; lines: { product_id: string; description: string; supplier_item_number?: string; quantity: number; unit_cost: number; tax_rate?: number; }[]; }
export interface PurchaseReceiptInput { line_id: string; quantity: number; location?: string; unit_cost?: number; idempotency_key: string; }
export interface UpdateCheckResult { current_version: string; latest_version: string; update_available: boolean; release_name: string; release_url: string; published_at: string | null; windows_installer_url: string | null; windows_installer_type: 'MSI' | 'EXE' | null; }

const baseUrl = (import.meta.env.VITE_API_BASE_URL ?? '').replace(/\/$/, '');
export const appVersion = import.meta.env.VITE_APP_VERSION ?? '0.16.0';
export const apiConfigured = Boolean(baseUrl);
export const standaloneConfigured = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
export const backendConfigured = apiConfigured || standaloneConfigured;
async function request<T>(path: string, init?: RequestInit): Promise<T> { const response = await fetch(`${baseUrl}${path}`, { ...init, headers: { 'Content-Type': 'application/json', ...(init?.headers ?? {}) } }); if (!response.ok) throw new Error(`API request failed (${response.status})`); return await response.json() as T; }
async function command<T>(name: string, args?: Record<string, unknown>): Promise<T> { try { return await invoke<T>(name, args); } catch (error) { const message = typeof error === 'string' ? error : error instanceof Error ? error.message : JSON.stringify(error); throw new Error(message || `Tauri command ${name} failed`); } }
function localOrApi<T>(name: string, path: string, args?: Record<string, unknown>, init?: RequestInit): Promise<T> { return standaloneConfigured ? command<T>(name, args) : request<T>(path, init); }
function versionParts(value: string): number[] { return value.replace(/^v/i, '').split('.').map((part) => Number.parseInt(part, 10) || 0); }
function isVersionNewer(latest: string, current: string): boolean { const latestParts = versionParts(latest); const currentParts = versionParts(current); for (let index = 0; index < Math.max(latestParts.length, currentParts.length); index += 1) { const latestPart = latestParts[index] ?? 0; const currentPart = currentParts[index] ?? 0; if (latestPart !== currentPart) return latestPart > currentPart; } return false; }

export const api = {
  listProducts: () => localOrApi<Product[]>('local_list_products', '/api/v1/products'),
  createProduct: (input: ProductInput) => localOrApi<Product>('local_create_product', '/api/v1/products', { input: { ...input, selling_price: String(input.selling_price) } }, { method: 'POST', body: JSON.stringify(input) }),
  updateProduct: (id: string, input: ProductInput) => localOrApi<Product>('local_update_product', `/api/v1/products/${id}`, { id, input: { ...input, selling_price: String(input.selling_price) } }, { method: 'PUT', body: JSON.stringify(input) }),
  archiveProduct: (id: string) => localOrApi<unknown>('local_archive_product', `/api/v1/products/${id}`, { id }, { method: 'DELETE' }),
  stockSummary: (id: string) => localOrApi<StockSummary>('local_stock_summary', `/api/v1/products/${id}/stock`, { id }),
  listStockMovements: (id: string) => localOrApi<StockMovement[]>('local_list_stock_movements', `/api/v1/products/${id}/stock/movements`, { id }),
  receiveStock: (id: string, quantity: number) => { const idempotencyKey = crypto.randomUUID(); return localOrApi<unknown>('local_receive_stock', `/api/v1/products/${id}/stock/receipts`, { id, input: { quantity: String(quantity), idempotency_key: idempotencyKey } }, { method: 'POST', body: JSON.stringify({ quantity, idempotency_key: idempotencyKey }) }); },
  listReservations: (id: string) => localOrApi<StockReservation[]>('local_list_reservations', `/api/v1/products/${id}/stock/reservations`, { id }),
  reserveStock: (id: string, input: ReservationInput) => localOrApi<StockReservation>('local_reserve_stock', `/api/v1/products/${id}/stock/reservations`, { id, input: { ...input, quantity: String(input.quantity) } }, { method: 'POST', body: JSON.stringify(input) }),
  releaseReservation: (reservationId: string) => localOrApi<StockReservation>('local_release_reservation', `/api/v1/stock/reservations/${reservationId}/release`, { reservation_id: reservationId }, { method: 'POST' }),
  issueStock: (id: string, input: IssueInput) => localOrApi<unknown>('local_issue_stock', `/api/v1/products/${id}/stock/issues`, { id, input: { ...input, quantity: String(input.quantity) } }, { method: 'POST', body: JSON.stringify(input) }),
  listRepairJobs: () => localOrApi<RepairJob[]>('local_list_jobs', '/api/v1/repair-jobs'),
  createRepairAsset: (input: RepairAssetInput) => localOrApi<{ id: string }>('local_create_repair_asset', '/api/v1/repair-assets', { input }, { method: 'POST', body: JSON.stringify(input) }),
  createRepairJob: (input: RepairJobInput) => localOrApi<RepairJob>('local_create_repair_job', '/api/v1/repair-jobs', { input: { ...input, estimate: input.estimate == null ? undefined : String(input.estimate) } }, { method: 'POST', body: JSON.stringify(input) }),
  updateJobStatus: (id: string, status: string) => localOrApi<RepairJob>('local_update_job_status', `/api/v1/repair-jobs/${id}/status`, { id, status }, { method: 'POST', body: JSON.stringify({ status }) }),
  listParties: () => localOrApi<Party[]>('local_list_parties', '/api/v1/parties'),
  createParty: (input: PartyInput) => localOrApi<Party>('local_create_party', '/api/v1/parties', { input }, { method: 'POST', body: JSON.stringify(input) }),
  updateParty: (id: string, input: PartyInput) => localOrApi<Party>('local_update_party', `/api/v1/parties/${id}`, { id, input }, { method: 'PUT', body: JSON.stringify(input) }),
  archiveParty: (id: string) => localOrApi<unknown>('local_archive_party', `/api/v1/parties/${id}`, { id }, { method: 'DELETE' }),
  getBusinessSettings: () => command<BusinessSettings>('local_get_business_settings'),
  saveBusinessSettings: (input: BusinessSettings) => command<BusinessSettings>('local_save_business_settings', { input }),
  listProductPhotos: (id: string) => localOrApi<ProductPhoto[]>('local_list_product_photos', `/api/v1/products/${id}/photos`, { product_id: id }),
  addProductPhoto: (id: string, input: ProductPhotoInput) => localOrApi<ProductPhoto>('local_add_product_photo', `/api/v1/products/${id}/photos`, { product_id: id, input }, { method: 'POST', body: JSON.stringify(input) }),
  listRefurbishmentJobs: () => localOrApi<RefurbishmentJob[]>('local_list_refurbishment_jobs', '/api/v1/refurbishment-jobs'),
  createRefurbishmentJob: (input: RefurbishmentJobInput) => localOrApi<RefurbishmentJob>('local_create_refurbishment_job', '/api/v1/refurbishment-jobs', { input: { ...input, estimate: input.estimate == null ? undefined : String(input.estimate) } }, { method: 'POST', body: JSON.stringify(input) }),
  updateRefurbishmentStatus: (id: string, status: string) => localOrApi<RefurbishmentJob>('local_update_refurbishment_status', `/api/v1/refurbishment-jobs/${id}/status`, { id, status }, { method: 'POST', body: JSON.stringify({ status }) }),
  listPurchaseOrders: () => localOrApi<PurchaseOrder[]>('local_list_purchase_orders', '/api/v1/purchase-orders'),
  getPurchaseOrder: (id: string) => localOrApi<PurchaseOrderDetail>('local_get_purchase_order', `/api/v1/purchase-orders/${id}`, { id }),
  createPurchaseOrder: (input: PurchaseOrderInput) => localOrApi<PurchaseOrderDetail>('local_create_purchase_order', '/api/v1/purchase-orders', { input: { ...input, lines: input.lines.map((line) => ({ ...line, quantity: String(line.quantity), unit_cost: String(line.unit_cost), tax_rate: String(line.tax_rate ?? 0) })) } }, { method: 'POST', body: JSON.stringify(input) }),
  receivePurchaseOrder: (id: string, input: PurchaseReceiptInput) => localOrApi<PurchaseOrderDetail>('local_receive_purchase_order', `/api/v1/purchase-orders/${id}/receive`, { id, input: { ...input, quantity: String(input.quantity), unit_cost: input.unit_cost == null ? undefined : String(input.unit_cost) } }, { method: 'POST', body: JSON.stringify(input) }),
  checkForUpdates: async (): Promise<UpdateCheckResult> => {
    const response = await fetch('https://api.github.com/repos/Sebba1976/Real-Management/releases/latest', { headers: { Accept: 'application/vnd.github+json' } });
    if (!response.ok) throw new Error(`Update check failed (${response.status})`);
    const release = await response.json() as { tag_name?: string; name?: string; html_url?: string; published_at?: string | null; assets?: { name?: string; browser_download_url?: string }[] };
    const latestVersion = release.tag_name ?? '';
    if (!latestVersion || !release.html_url) throw new Error('The repository returned an invalid release record.');
    const msi = (release.assets ?? []).find((asset) => asset.name?.toLowerCase().endsWith('.msi'));
    const exe = (release.assets ?? []).find((asset) => asset.name?.toLowerCase().endsWith('-setup.exe'));
    const installer = msi ?? exe;
    return { current_version: appVersion, latest_version: latestVersion, update_available: isVersionNewer(latestVersion, appVersion), release_name: release.name ?? latestVersion, release_url: release.html_url, published_at: release.published_at ?? null, windows_installer_url: installer?.browser_download_url ?? null, windows_installer_type: msi ? 'MSI' : exe ? 'EXE' : null };
  },
};
