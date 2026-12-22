<script lang="ts">
  import { onMount } from 'svelte';

  type View = 'dashboard' | 'inventory' | 'contacts';
  type ContactRole = 'Customer' | 'Supplier' | 'Both';

  interface Product {
    id: string;
    name: string;
    sku: string;
    brand: string;
    category: string;
    price: number;
    quantity: number;
  }

  interface Contact {
    id: string;
    name: string;
    role: ContactRole;
    email: string;
    phone: string;
  }

  const productStorageKey = 'real-management.products.v1';
  const contactStorageKey = 'real-management.contacts.v1';

  let view: View = 'dashboard';
  let products: Product[] = [];
  let contacts: Contact[] = [];
  let productSearch = '';
  let contactSearch = '';
  let showProductForm = false;
  let showContactForm = false;
  let productMessage = '';
  let contactMessage = '';

  let productDraft = { name: '', sku: '', brand: '', category: '', price: 0, quantity: 0 };
  let contactDraft = { name: '', role: 'Customer' as ContactRole, email: '', phone: '' };

  const navigation: { id: View; label: string; icon: string }[] = [
    { id: 'dashboard', label: 'Dashboard', icon: '⌂' },
    { id: 'inventory', label: 'Inventory', icon: '▦' },
    { id: 'contacts', label: 'Customers & Suppliers', icon: '♙' },
  ];

  onMount(() => {
    products = readStorage<Product>(productStorageKey);
    contacts = readStorage<Contact>(contactStorageKey);
  });

  $: filteredProducts = products.filter((product) =>
    `${product.name} ${product.sku} ${product.brand} ${product.category}`.toLowerCase().includes(productSearch.toLowerCase().trim()),
  );
  $: filteredContacts = contacts.filter((contact) =>
    `${contact.name} ${contact.role} ${contact.email} ${contact.phone}`.toLowerCase().includes(contactSearch.toLowerCase().trim()),
  );
  $: totalStock = products.reduce((total, product) => total + product.quantity, 0);
  $: catalogueValue = products.reduce((total, product) => total + product.quantity * product.price, 0);
  $: pageTitle = navigation.find((item) => item.id === view)?.label ?? 'Dashboard';

  function readStorage<T>(key: string): T[] {
    try {
      const stored = localStorage.getItem(key);
      return stored ? JSON.parse(stored) as T[] : [];
    } catch {
      return [];
    }
  }

  function saveStorage<T>(key: string, value: T[]): void {
    localStorage.setItem(key, JSON.stringify(value));
  }

  function newId(): string {
    return crypto.randomUUID();
  }

  function formatAUD(value: number): string {
    return new Intl.NumberFormat('en-AU', { style: 'currency', currency: 'AUD' }).format(value);
  }

  function addProduct(event: SubmitEvent): void {
    event.preventDefault();
    const name = productDraft.name.trim();
    const sku = productDraft.sku.trim().toUpperCase();
    if (!name || !sku) {
      productMessage = 'Product name and SKU are required.';
      return;
    }
    if (products.some((product) => product.sku.toLowerCase() === sku.toLowerCase())) {
      productMessage = `SKU ${sku} is already in the catalogue.`;
      return;
    }
    const product: Product = {
      id: newId(), name, sku, brand: productDraft.brand.trim(),
      category: productDraft.category.trim() || 'Uncategorised',
      price: Math.max(0, Number(productDraft.price) || 0),
      quantity: Math.max(0, Math.round(Number(productDraft.quantity) || 0)),
    };
    products = [product, ...products];
    saveStorage(productStorageKey, products);
    productDraft = { name: '', sku: '', brand: '', category: '', price: 0, quantity: 0 };
    productMessage = '';
    showProductForm = false;
  }

  function addContact(event: SubmitEvent): void {
    event.preventDefault();
    const name = contactDraft.name.trim();
    if (!name) {
      contactMessage = 'A contact name is required.';
      return;
    }
    const contact: Contact = {
      id: newId(), name, role: contactDraft.role,
      email: contactDraft.email.trim(), phone: contactDraft.phone.trim(),
    };
    contacts = [contact, ...contacts];
    saveStorage(contactStorageKey, contacts);
    contactDraft = { name: '', role: 'Customer', email: '', phone: '' };
    contactMessage = '';
    showContactForm = false;
  }

  function removeProduct(id: string): void {
    products = products.filter((product) => product.id !== id);
    saveStorage(productStorageKey, products);
  }

  function removeContact(id: string): void {
    contacts = contacts.filter((contact) => contact.id !== id);
    saveStorage(contactStorageKey, contacts);
  }
</script>

<svelte:head>
  <meta name="description" content="Real Management inventory and business management" />
</svelte:head>

<div class="app-shell">
  <aside class="sidebar" aria-label="Main navigation">
    <div class="logo-block"><div class="logo-mark">RM</div><div><strong>Real</strong><span>Management</span></div></div>
    <p class="nav-label">Workspace</p>
    <nav>
      {#each navigation as item}
        <button class:active={view === item.id} aria-current={view === item.id ? 'page' : undefined} on:click={() => { view = item.id; }}><span class="nav-icon" aria-hidden="true">{item.icon}</span>{item.label}</button>
      {/each}
    </nav>
    <div class="sidebar-footer"><span class="online-dot"></span><div><strong>Local workspace</strong><small>Changes are saved in this browser</small></div></div>
  </aside>

  <div class="content-area">
    <header class="topbar"><div><p class="eyebrow">Business workspace</p><h1>{pageTitle}</h1></div><div class="topbar-meta"><span class="date-label">Australian English · AUD</span><div class="avatar">RM</div></div></header>

    <main>
      {#if view === 'dashboard'}
        <section class="welcome-row"><div><p class="eyebrow accent">Getting started</p><h2>Your workspace at a glance</h2><p class="muted">Start by adding your products and customers. Everything entered here is stored locally for testing.</p></div><button class="primary" on:click={() => { view = 'inventory'; showProductForm = true; }}>＋ Add your first product</button></section>
        <section class="stat-grid" aria-label="Workspace summary"><article class="stat-card"><span class="stat-icon blue">▦</span><div><span class="stat-label">Catalogue items</span><strong>{products.length}</strong><small>{totalStock} units on hand</small></div></article><article class="stat-card"><span class="stat-icon green">♙</span><div><span class="stat-label">Customers & suppliers</span><strong>{contacts.length}</strong><small>Local contacts</small></div></article><article class="stat-card"><span class="stat-icon amber">$</span><div><span class="stat-label">Catalogue value</span><strong>{formatAUD(catalogueValue)}</strong><small>Based on quantity × price</small></div></article></section>
        <section class="dashboard-grid"><article class="panel getting-started"><div class="panel-heading"><div><p class="eyebrow">First workflow</p><h3>Set up your catalogue</h3></div><span class="step-count">{products.length > 0 ? '1 / 1' : '0 / 1'}</span></div><div class="progress"><span class:complete={products.length > 0}></span></div><p class="muted">Products are the foundation for stock, jobs, purchasing and invoices. Add a real item to begin testing the workflow.</p><button class="text-button" on:click={() => { view = 'inventory'; }}>Open inventory →</button></article><article class="panel quick-actions"><div class="panel-heading"><div><p class="eyebrow">Shortcuts</p><h3>Quick actions</h3></div></div><button on:click={() => { view = 'inventory'; showProductForm = true; }}><span class="action-icon blue">＋</span><span><strong>Add product</strong><small>Catalogue a stock item</small></span><span>→</span></button><button on:click={() => { view = 'contacts'; showContactForm = true; }}><span class="action-icon green">＋</span><span><strong>Add customer or supplier</strong><small>Create a business contact</small></span><span>→</span></button></article></section>
      {:else if view === 'inventory'}
        <section class="page-intro"><div><p class="eyebrow accent">Catalogue & stock</p><h2>Inventory</h2><p class="muted">Keep your product catalogue ready for stock movements and sales.</p></div><button class="primary" on:click={() => { showProductForm = !showProductForm; productMessage = ''; }}>{showProductForm ? 'Close form' : '＋ Add product'}</button></section>
        {#if showProductForm}<form class="panel form-panel" on:submit={addProduct}><div class="panel-heading"><div><h3>Add product</h3><p class="muted">Enter the catalogue details you know now; more stock controls will follow.</p></div></div><div class="form-grid"><label>Product name<input bind:value={productDraft.name} placeholder="e.g. USB-C charger" required /></label><label>Internal SKU<input bind:value={productDraft.sku} placeholder="e.g. CHG-USB-C-01" required /></label><label>Brand / manufacturer<input bind:value={productDraft.brand} placeholder="Optional" /></label><label>Category<input bind:value={productDraft.category} placeholder="e.g. Accessories" /></label><label>Selling price (AUD)<input type="number" min="0" step="0.01" bind:value={productDraft.price} /></label><label>Opening quantity<input type="number" min="0" step="1" bind:value={productDraft.quantity} /></label></div>{#if productMessage}<p class="form-error" role="alert">{productMessage}</p>{/if}<div class="form-actions"><button type="button" class="secondary" on:click={() => { showProductForm = false; }}>Cancel</button><button type="submit" class="primary">Save product</button></div></form>{/if}
        <section class="panel table-panel"><div class="table-toolbar"><div><h3>Product catalogue</h3><span class="muted">{products.length} {products.length === 1 ? 'item' : 'items'}</span></div><input class="search" bind:value={productSearch} placeholder="Search name, SKU or brand" aria-label="Search product catalogue" /></div>{#if filteredProducts.length > 0}<div class="table-wrap"><table><thead><tr><th>Product</th><th>SKU</th><th>Category</th><th>Price</th><th>On hand</th><th><span class="sr-only">Actions</span></th></tr></thead><tbody>{#each filteredProducts as product (product.id)}<tr><td><strong>{product.name}</strong>{#if product.brand}<small>{product.brand}</small>{/if}</td><td><code>{product.sku}</code></td><td>{product.category}</td><td>{formatAUD(product.price)}</td><td><span class="quantity">{product.quantity}</span></td><td><button class="icon-button" aria-label={`Remove ${product.name}`} on:click={() => removeProduct(product.id)}>×</button></td></tr>{/each}</tbody></table></div>{:else}<div class="empty-state"><span class="empty-icon">▦</span><h3>{productSearch ? 'No matching products' : 'Your catalogue is empty'}</h3><p>{productSearch ? 'Try a different search term.' : 'Add your first product to start testing inventory.'}</p>{#if !productSearch}<button class="primary" on:click={() => { showProductForm = true; }}>＋ Add product</button>{/if}</div>{/if}</section>
      {:else}
        <section class="page-intro"><div><p class="eyebrow accent">Business relationships</p><h2>Customers & suppliers</h2><p class="muted">Keep one shared contact record for the people and businesses you work with.</p></div><button class="primary" on:click={() => { showContactForm = !showContactForm; contactMessage = ''; }}>{showContactForm ? 'Close form' : '＋ Add contact'}</button></section>
        {#if showContactForm}<form class="panel form-panel" on:submit={addContact}><div class="panel-heading"><div><h3>Add customer or supplier</h3><p class="muted">This local contact list is ready for the catalogue and job workflows.</p></div></div><div class="form-grid"><label>Name or organisation<input bind:value={contactDraft.name} placeholder="e.g. Acme Repairs" required /></label><label>Role<select bind:value={contactDraft.role}><option>Customer</option><option>Supplier</option><option>Both</option></select></label><label>Email<input type="email" bind:value={contactDraft.email} placeholder="Optional" /></label><label>Phone<input bind:value={contactDraft.phone} placeholder="Optional" /></label></div>{#if contactMessage}<p class="form-error" role="alert">{contactMessage}</p>{/if}<div class="form-actions"><button type="button" class="secondary" on:click={() => { showContactForm = false; }}>Cancel</button><button type="submit" class="primary">Save contact</button></div></form>{/if}
        <section class="panel table-panel"><div class="table-toolbar"><div><h3>Contacts</h3><span class="muted">{contacts.length} {contacts.length === 1 ? 'contact' : 'contacts'}</span></div><input class="search" bind:value={contactSearch} placeholder="Search contacts" aria-label="Search contacts" /></div>{#if filteredContacts.length > 0}<div class="table-wrap"><table><thead><tr><th>Name</th><th>Role</th><th>Email</th><th>Phone</th><th><span class="sr-only">Actions</span></th></tr></thead><tbody>{#each filteredContacts as contact (contact.id)}<tr><td><strong>{contact.name}</strong></td><td><span class="role-badge" class:customer={contact.role === 'Customer'} class:supplier={contact.role === 'Supplier'}>{contact.role}</span></td><td>{contact.email || '—'}</td><td>{contact.phone || '—'}</td><td><button class="icon-button" aria-label={`Remove ${contact.name}`} on:click={() => removeContact(contact.id)}>×</button></td></tr>{/each}</tbody></table></div>{:else}<div class="empty-state"><span class="empty-icon">♙</span><h3>{contactSearch ? 'No matching contacts' : 'No contacts yet'}</h3><p>{contactSearch ? 'Try a different search term.' : 'Add a customer or supplier to start building your workspace.'}</p>{#if !contactSearch}<button class="primary" on:click={() => { showContactForm = true; }}>＋ Add contact</button>{/if}</div>{/if}</section>
      {/if}
    </main>
    <footer><span>Real Management · Local test workspace</span><span>v0.3.0 foundation slice</span></footer>
  </div>
</div>
