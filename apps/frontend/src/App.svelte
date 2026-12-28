<script lang="ts">
  import { onMount } from 'svelte';
  import { api, apiConfigured, type Party, type PartyInput, type Product, type ProductInput } from './lib/api';

  type View = 'dashboard' | 'inventory' | 'contacts';
  type ContactRole = 'Customer' | 'Supplier' | 'Both';
  type LocalProduct = Product & { quantity: number };
  type LocalContact = Party & { role: ContactRole };

  const productStorageKey = 'real-management.products.v1';
  const contactStorageKey = 'real-management.contacts.v1';
  const blankProduct = { name: '', sku: '', brand: '', category: '', price: 0, quantity: 0 };
  const blankContact = { name: '', role: 'Customer' as ContactRole, email: '', phone: '' };
  let view: View = 'dashboard'; let products: LocalProduct[] = []; let contacts: LocalContact[] = [];
  let productSearch = ''; let contactSearch = ''; let showProductForm = false; let showContactForm = false;
  let editingProductId: string | null = null; let editingContactId: string | null = null;
  let productMessage = ''; let contactMessage = ''; let connectionMessage = apiConfigured ? 'Connecting to the PostgreSQL API…' : 'Local browser mode';
  let productDraft = { ...blankProduct }; let contactDraft = { ...blankContact };
  const navigation: { id: View; label: string; icon: string }[] = [{ id: 'dashboard', label: 'Dashboard', icon: '⌂' }, { id: 'inventory', label: 'Inventory', icon: '▦' }, { id: 'contacts', label: 'Customers & Suppliers', icon: '♙' }];

  onMount(() => { void loadRecords(); });
  $: filteredProducts = products.filter((p) => `${p.name} ${p.sku} ${p.brand ?? ''} ${p.category ?? ''}`.toLowerCase().includes(productSearch.toLowerCase().trim()));
  $: filteredContacts = contacts.filter((p) => `${p.display_name} ${p.email ?? ''} ${p.phone ?? ''}`.toLowerCase().includes(contactSearch.toLowerCase().trim()));
  $: totalStock = products.reduce((total, p) => total + p.quantity, 0);
  $: catalogueValue = products.reduce((total, p) => total + p.quantity * Number(p.selling_price), 0);
  $: pageTitle = navigation.find((item) => item.id === view)?.label ?? 'Dashboard';

  async function loadRecords(): Promise<void> {
    if (!apiConfigured) { products = readStorage<LocalProduct>(productStorageKey); contacts = readStorage<LocalContact>(contactStorageKey); return; }
    try { const [apiProducts, apiParties] = await Promise.all([api.listProducts(), api.listParties()]); products = apiProducts.map((p) => ({ ...p, quantity: 0 })); contacts = apiParties.map((p) => ({ ...p, role: 'Customer' as ContactRole })); connectionMessage = 'Connected to PostgreSQL API'; }
    catch (error) { connectionMessage = `API unavailable: ${error instanceof Error ? error.message : 'check the server'}`; products = readStorage<LocalProduct>(productStorageKey); contacts = readStorage<LocalContact>(contactStorageKey); }
  }
  function readStorage<T>(key: string): T[] { try { const stored = localStorage.getItem(key); return stored ? JSON.parse(stored) as T[] : []; } catch { return []; } }
  function saveStorage<T>(key: string, value: T[]): void { localStorage.setItem(key, JSON.stringify(value)); }
  function newId(): string { return crypto.randomUUID(); }
  function formatAUD(value: number): string { return new Intl.NumberFormat('en-AU', { style: 'currency', currency: 'AUD' }).format(value); }
  function startNewProduct(): void { editingProductId = null; productDraft = { ...blankProduct }; productMessage = ''; showProductForm = true; }
  function editProduct(p: LocalProduct): void { editingProductId = p.id; productDraft = { name: p.name, sku: p.sku, brand: p.brand ?? '', category: p.category ?? '', price: Number(p.selling_price), quantity: p.quantity }; productMessage = ''; showProductForm = true; }
  function startNewContact(): void { editingContactId = null; contactDraft = { ...blankContact }; contactMessage = ''; showContactForm = true; }
  function editContact(p: LocalContact): void { editingContactId = p.id; contactDraft = { name: p.display_name, role: p.role, email: p.email ?? '', phone: p.phone ?? '' }; contactMessage = ''; showContactForm = true; }

  async function saveProduct(event: SubmitEvent): Promise<void> {
    event.preventDefault(); const name = productDraft.name.trim(); const sku = productDraft.sku.trim().toUpperCase();
    if (!name || !sku) { productMessage = 'Product name and SKU are required.'; return; }
    if (products.some((p) => p.sku.toLowerCase() === sku.toLowerCase() && p.id !== editingProductId)) { productMessage = `SKU ${sku} is already in the catalogue.`; return; }
    const input: ProductInput = { name, sku, brand: productDraft.brand.trim(), category: productDraft.category.trim() || 'Uncategorised', selling_price: Math.max(0, Number(productDraft.price) || 0) };
    try {
      if (apiConfigured) { const saved = editingProductId ? await api.updateProduct(editingProductId, input) : await api.createProduct(input); const local = { ...saved, quantity: editingProductId ? (products.find((p) => p.id === editingProductId)?.quantity ?? 0) : Math.max(0, Math.round(Number(productDraft.quantity) || 0)) }; products = editingProductId ? products.map((p) => p.id === local.id ? local : p) : [local, ...products]; }
      else { const local: LocalProduct = { id: editingProductId ?? newId(), ...input, brand: input.brand ?? null, category: input.category ?? null, model_part_number: null, currency: 'AUD', active: true, version: 1, quantity: Math.max(0, Math.round(Number(productDraft.quantity) || 0)) }; products = editingProductId ? products.map((p) => p.id === local.id ? { ...p, ...local, quantity: p.quantity } : p) : [local, ...products]; saveStorage(productStorageKey, products); }
      productDraft = { ...blankProduct }; productMessage = ''; showProductForm = false; connectionMessage = apiConfigured ? 'Saved to PostgreSQL API' : 'Saved in this browser';
    } catch (error) { productMessage = error instanceof Error ? error.message : 'Unable to save product.'; }
  }

  async function saveContact(event: SubmitEvent): Promise<void> {
    event.preventDefault(); const name = contactDraft.name.trim(); if (!name) { contactMessage = 'A contact name is required.'; return; }
    const input: PartyInput = { display_name: name, email: contactDraft.email.trim(), phone: contactDraft.phone.trim(), roles: contactDraft.role === 'Both' ? ['customer', 'supplier'] : [contactDraft.role.toLowerCase()] };
    try {
      if (apiConfigured) { const saved = editingContactId ? await api.updateParty(editingContactId, input) : await api.createParty(input); const local = { ...saved, role: contactDraft.role }; contacts = editingContactId ? contacts.map((p) => p.id === local.id ? { ...p, ...local } : p) : [local, ...contacts]; }
      else { const local: LocalContact = { id: editingContactId ?? newId(), display_name: name, email: input.email ?? null, phone: input.phone ?? null, active: true, version: 1, role: contactDraft.role }; contacts = editingContactId ? contacts.map((p) => p.id === local.id ? { ...p, ...local } : p) : [local, ...contacts]; saveStorage(contactStorageKey, contacts); }
      contactDraft = { ...blankContact }; contactMessage = ''; showContactForm = false; connectionMessage = apiConfigured ? 'Saved to PostgreSQL API' : 'Saved in this browser';
    } catch (error) { contactMessage = error instanceof Error ? error.message : 'Unable to save contact.'; }
  }
  async function removeProduct(p: LocalProduct): Promise<void> { if (!confirm(`Archive ${p.name}?`)) return; if (apiConfigured) await api.archiveProduct(p.id); products = products.filter((item) => item.id !== p.id); if (!apiConfigured) saveStorage(productStorageKey, products); }
  async function removeContact(p: LocalContact): Promise<void> { if (!confirm(`Archive ${p.display_name}?`)) return; if (apiConfigured) await api.archiveParty(p.id); contacts = contacts.filter((item) => item.id !== p.id); if (!apiConfigured) saveStorage(contactStorageKey, contacts); }
</script>

<svelte:head><meta name="description" content="Real Management inventory and business management" /></svelte:head>
<div class="app-shell">
  <aside class="sidebar" aria-label="Main navigation"><div class="logo-block"><div class="logo-mark">RM</div><div><strong>Real</strong><span>Management</span></div></div><p class="nav-label">Workspace</p><nav>{#each navigation as item}<button class:active={view === item.id} aria-current={view === item.id ? 'page' : undefined} on:click={() => { view = item.id; }}><span class="nav-icon" aria-hidden="true">{item.icon}</span>{item.label}</button>{/each}</nav><div class="sidebar-footer"><span class="online-dot"></span><div><strong>{apiConfigured ? 'API workspace' : 'Local workspace'}</strong><small>{connectionMessage}</small></div></div></aside>
  <div class="content-area"><header class="topbar"><div><p class="eyebrow">Business workspace</p><h1>{pageTitle}</h1></div><div class="topbar-meta"><span class="date-label">Australian English · AUD</span><div class="avatar">RM</div></div></header>
    <main>
      {#if view === 'dashboard'}
        <section class="welcome-row"><div><p class="eyebrow accent">Getting started</p><h2>Your workspace at a glance</h2><p class="muted">Products and contacts can now be opened and edited. {apiConfigured ? 'Records are served by the Rust PostgreSQL API.' : 'This browser is using local persistence until an API URL is configured.'}</p></div><button class="primary" on:click={() => { view = 'inventory'; startNewProduct(); }}>＋ Add your first product</button></section>
        <section class="stat-grid" aria-label="Workspace summary"><article class="stat-card"><span class="stat-icon blue">▦</span><div><span class="stat-label">Catalogue items</span><strong>{products.length}</strong><small>{totalStock} units on hand</small></div></article><article class="stat-card"><span class="stat-icon green">♙</span><div><span class="stat-label">Customers & suppliers</span><strong>{contacts.length}</strong><small>{apiConfigured ? 'PostgreSQL records' : 'Browser records'}</small></div></article><article class="stat-card"><span class="stat-icon amber">$</span><div><span class="stat-label">Catalogue value</span><strong>{formatAUD(catalogueValue)}</strong><small>Based on quantity × price</small></div></article></section>
        <section class="dashboard-grid"><article class="panel getting-started"><div class="panel-heading"><div><p class="eyebrow">First workflow</p><h3>Set up your catalogue</h3></div><span class="step-count">{products.length > 0 ? '1 / 1' : '0 / 1'}</span></div><div class="progress"><span class:complete={products.length > 0}></span></div><p class="muted">The catalogue and shared contact records are the foundation for stock, jobs, purchasing and invoices.</p><button class="text-button" on:click={() => { view = 'inventory'; }}>Open inventory →</button></article><article class="panel quick-actions"><div class="panel-heading"><div><p class="eyebrow">Shortcuts</p><h3>Quick actions</h3></div></div><button on:click={() => { view = 'inventory'; startNewProduct(); }}><span class="action-icon blue">＋</span><span><strong>Add product</strong><small>Catalogue a stock item</small></span><span>→</span></button><button on:click={() => { view = 'contacts'; startNewContact(); }}><span class="action-icon green">＋</span><span><strong>Add customer or supplier</strong><small>Create a business contact</small></span><span>→</span></button></article></section>
      {:else if view === 'inventory'}
        <section class="page-intro"><div><p class="eyebrow accent">Catalogue & stock</p><h2>Inventory</h2><p class="muted">Open an existing row to edit it, or archive it without deleting history.</p></div><button class="primary" on:click={() => { showProductForm ? showProductForm = false : startNewProduct(); }}>{showProductForm ? 'Close form' : '＋ Add product'}</button></section>
        {#if showProductForm}<form class="panel form-panel" on:submit={saveProduct}><div class="panel-heading"><div><h3>{editingProductId ? 'Edit product' : 'Add product'}</h3><p class="muted">Catalogue details are validated before they are saved.</p></div></div><div class="form-grid"><label>Product name<input bind:value={productDraft.name} required /></label><label>Internal SKU<input bind:value={productDraft.sku} required /></label><label>Brand / manufacturer<input bind:value={productDraft.brand} /></label><label>Category<input bind:value={productDraft.category} /></label><label>Selling price (AUD)<input type="number" min="0" step="0.01" bind:value={productDraft.price} /></label>{#if !editingProductId}<label>Opening quantity<input type="number" min="0" step="1" bind:value={productDraft.quantity} /></label>{/if}</div>{#if productMessage}<p class="form-error" role="alert">{productMessage}</p>{/if}<div class="form-actions"><button type="button" class="secondary" on:click={() => { showProductForm = false; }}>Cancel</button><button type="submit" class="primary">{editingProductId ? 'Save changes' : 'Save product'}</button></div></form>{/if}
        <section class="panel table-panel"><div class="table-toolbar"><div><h3>Product catalogue</h3><span class="muted">{products.length} {products.length === 1 ? 'item' : 'items'}</span></div><input class="search" bind:value={productSearch} placeholder="Search name, SKU or brand" aria-label="Search product catalogue" /></div>{#if filteredProducts.length > 0}<div class="table-wrap"><table><thead><tr><th>Product</th><th>SKU</th><th>Category</th><th>Price</th><th>On hand</th><th>Actions</th></tr></thead><tbody>{#each filteredProducts as product (product.id)}<tr><td><strong>{product.name}</strong>{#if product.brand}<small>{product.brand}</small>{/if}</td><td><code>{product.sku}</code></td><td>{product.category ?? 'Uncategorised'}</td><td>{formatAUD(Number(product.selling_price))}</td><td><span class="quantity">{product.quantity}</span></td><td class="row-actions"><button class="secondary small-button" on:click={() => editProduct(product)}>Edit</button><button class="icon-button" aria-label={`Archive ${product.name}`} on:click={() => void removeProduct(product)}>×</button></td></tr>{/each}</tbody></table></div>{:else}<div class="empty-state"><span class="empty-icon">▦</span><h3>{productSearch ? 'No matching products' : 'Your catalogue is empty'}</h3><p>{productSearch ? 'Try a different search term.' : 'Add your first product to start testing inventory.'}</p>{#if !productSearch}<button class="primary" on:click={startNewProduct}>＋ Add product</button>{/if}</div>{/if}</section>
      {:else}
        <section class="page-intro"><div><p class="eyebrow accent">Business relationships</p><h2>Customers & suppliers</h2><p class="muted">Open, edit or archive shared customer and supplier records.</p></div><button class="primary" on:click={() => { showContactForm ? showContactForm = false : startNewContact(); }}>{showContactForm ? 'Close form' : '＋ Add contact'}</button></section>
        {#if showContactForm}<form class="panel form-panel" on:submit={saveContact}><div class="panel-heading"><div><h3>{editingContactId ? 'Edit contact' : 'Add customer or supplier'}</h3><p class="muted">A party can be a customer, supplier or both.</p></div></div><div class="form-grid"><label>Name or organisation<input bind:value={contactDraft.name} required /></label><label>Role<select bind:value={contactDraft.role}><option>Customer</option><option>Supplier</option><option>Both</option></select></label><label>Email<input type="email" bind:value={contactDraft.email} /></label><label>Phone<input bind:value={contactDraft.phone} /></label></div>{#if contactMessage}<p class="form-error" role="alert">{contactMessage}</p>{/if}<div class="form-actions"><button type="button" class="secondary" on:click={() => { showContactForm = false; }}>Cancel</button><button type="submit" class="primary">{editingContactId ? 'Save changes' : 'Save contact'}</button></div></form>{/if}
        <section class="panel table-panel"><div class="table-toolbar"><div><h3>Contacts</h3><span class="muted">{contacts.length} {contacts.length === 1 ? 'contact' : 'contacts'}</span></div><input class="search" bind:value={contactSearch} placeholder="Search contacts" aria-label="Search contacts" /></div>{#if filteredContacts.length > 0}<div class="table-wrap"><table><thead><tr><th>Name</th><th>Role</th><th>Email</th><th>Phone</th><th>Actions</th></tr></thead><tbody>{#each filteredContacts as contact (contact.id)}<tr><td><strong>{contact.display_name}</strong></td><td><span class="role-badge customer">{contact.role}</span></td><td>{contact.email || '—'}</td><td>{contact.phone || '—'}</td><td class="row-actions"><button class="secondary small-button" on:click={() => editContact(contact)}>Edit</button><button class="icon-button" aria-label={`Archive ${contact.display_name}`} on:click={() => void removeContact(contact)}>×</button></td></tr>{/each}</tbody></table></div>{:else}<div class="empty-state"><span class="empty-icon">♙</span><h3>{contactSearch ? 'No matching contacts' : 'No contacts yet'}</h3><p>{contactSearch ? 'Try a different search term.' : 'Add a customer or supplier to start building your workspace.'}</p>{#if !contactSearch}<button class="primary" on:click={startNewContact}>＋ Add contact</button>{/if}</div>{/if}</section>
      {/if}
    </main><footer><span>Real Management · {connectionMessage}</span><span>v0.4.0 persistence slice</span></footer>
  </div>
</div>
