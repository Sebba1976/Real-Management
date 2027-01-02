use chrono::Utc;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{sqlite::SqlitePoolOptions, SqlitePool};
use tauri::State;
use uuid::Uuid;

pub struct LocalDb(pub SqlitePool);

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Product {
    pub id: String,
    pub name: String,
    pub sku: String,
    pub brand: Option<String>,
    pub category: Option<String>,
    pub selling_price: String,
    pub currency: String,
    pub active: i64,
    pub version: i64,
}
#[derive(Debug, Deserialize)]
pub struct ProductInput {
    pub name: String,
    pub sku: String,
    pub brand: Option<String>,
    pub category: Option<String>,
    pub selling_price: String,
}
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Party {
    pub id: String,
    pub display_name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub active: i64,
    pub version: i64,
}
#[derive(Debug, Deserialize)]
pub struct PartyInput {
    pub display_name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub roles: Vec<String>,
}
#[derive(Debug, Serialize)]
pub struct StockSummary {
    pub product_id: String,
    pub on_hand: String,
    pub reserved: String,
    pub available: String,
}
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct StockMovement {
    pub id: String,
    pub product_id: String,
    pub movement_type: String,
    pub quantity: String,
    pub location: String,
    pub unit_cost: Option<String>,
    pub source_reference: Option<String>,
    pub idempotency_key: String,
    pub created_at: String,
}
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct StockReservation {
    pub id: String,
    pub product_id: String,
    pub quantity: String,
    pub location: String,
    pub purpose: String,
    pub status: String,
    pub source_reference: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}
#[derive(Debug, Deserialize)]
pub struct ReservationInput {
    pub quantity: String,
    pub location: Option<String>,
    pub purpose: String,
    pub source_reference: Option<String>,
}
#[derive(Debug, Deserialize)]
pub struct IssueInput {
    pub quantity: String,
    pub reservation_id: Option<String>,
    pub location: Option<String>,
    pub source_reference: Option<String>,
    pub idempotency_key: String,
}
#[derive(Debug, Deserialize)]
pub struct ReceiptInput {
    pub quantity: String,
    pub idempotency_key: String,
}
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct RepairJob {
    pub id: String,
    pub job_number: String,
    pub customer_party_id: String,
    pub repair_asset_id: String,
    pub status: String,
    pub priority: String,
    pub client_fault: String,
    pub estimate: Option<String>,
    pub intake_at: String,
}
#[derive(Debug, Deserialize)]
pub struct RepairAssetInput {
    pub customer_party_id: String,
    pub description: String,
    pub identifier_type: String,
    pub identifier_value: Option<String>,
}
#[derive(Debug, Deserialize)]
pub struct RepairJobInput {
    pub customer_party_id: String,
    pub repair_asset_id: String,
    pub client_fault: String,
    pub priority: String,
    pub estimate: Option<String>,
}
#[derive(Debug, Deserialize, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct BusinessSettingsInput {
    pub business_name: String,
    pub legal_name: String,
    pub trading_name: String,
    pub abn: String,
    pub email: String,
    pub phone: String,
    pub address: String,
    pub currency: String,
    pub timezone: String,
    pub default_tax_code: String,
    pub default_tax_rate: String,
    pub logo_data_url: Option<String>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct ProductPhoto {
    pub id: String,
    pub product_id: String,
    pub data_url: String,
    pub caption: Option<String>,
    pub primary_photo: i64,
    pub publication_approved: i64,
    pub created_at: String,
}
#[derive(Debug, Deserialize)]
pub struct ProductPhotoInput {
    pub data_url: String,
    pub caption: Option<String>,
    pub primary_photo: bool,
}
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct RefurbishmentJob {
    pub id: String,
    pub job_number: String,
    pub product_id: String,
    pub status: String,
    pub priority: String,
    pub fault: String,
    pub estimate: Option<String>,
    pub internal_notes: Option<String>,
    pub intake_at: String,
    pub version: i64,
    pub updated_at: String,
}
#[derive(Debug, Deserialize)]
pub struct RefurbishmentJobInput {
    pub product_id: String,
    pub fault: String,
    pub priority: String,
    pub estimate: Option<String>,
    pub internal_notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct IdResponse {
    pub id: String,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct PurchaseOrder {
    pub id: String,
    pub order_number: String,
    pub supplier_party_id: String,
    pub order_date: String,
    pub status: String,
    pub currency: String,
    pub notes: Option<String>,
    pub version: i64,
    pub created_at: String,
    pub updated_at: String,
}
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct PurchaseOrderLine {
    pub id: String,
    pub purchase_order_id: String,
    pub product_id: String,
    pub description: String,
    pub supplier_item_number: Option<String>,
    pub quantity: String,
    pub unit_cost: String,
    pub tax_rate: String,
    pub received_quantity: String,
    pub created_at: String,
}
#[derive(Debug, Serialize)]
pub struct PurchaseOrderDetail {
    pub id: String,
    pub order_number: String,
    pub supplier_party_id: String,
    pub order_date: String,
    pub status: String,
    pub currency: String,
    pub notes: Option<String>,
    pub version: i64,
    pub created_at: String,
    pub updated_at: String,
    pub lines: Vec<PurchaseOrderLine>,
}
#[derive(Debug, Deserialize)]
pub struct PurchaseOrderInput {
    pub supplier_party_id: String,
    pub currency: Option<String>,
    pub notes: Option<String>,
    pub lines: Vec<PurchaseOrderLineInput>,
}
#[derive(Debug, Deserialize)]
pub struct PurchaseOrderLineInput {
    pub product_id: String,
    pub description: String,
    pub supplier_item_number: Option<String>,
    pub quantity: String,
    pub unit_cost: String,
    pub tax_rate: Option<String>,
}
#[derive(Debug, Deserialize)]
pub struct PurchaseReceiptInput {
    pub line_id: String,
    pub quantity: String,
    pub location: Option<String>,
    pub unit_cost: Option<String>,
    pub idempotency_key: String,
}

pub async fn create_pool(path: std::path::PathBuf) -> Result<LocalDb, sqlx::Error> {
    let url = format!(
        "sqlite://{}?mode=rwc",
        path.to_string_lossy().replace('\\', "/")
    );
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect(&url)
        .await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(LocalDb(pool))
}

fn now() -> String {
    Utc::now().to_rfc3339()
}
fn new_id() -> String {
    Uuid::new_v4().to_string()
}

#[tauri::command]
pub async fn local_list_products(db: State<'_, LocalDb>) -> Result<Vec<Product>, String> {
    sqlx::query_as("SELECT id,name,sku,brand,category,selling_price,currency,active,version FROM products WHERE archived_at IS NULL ORDER BY name,sku").fetch_all(&db.0).await.map_err(|e| e.to_string())
}
#[tauri::command]
pub async fn local_create_product(
    db: State<'_, LocalDb>,
    input: ProductInput,
) -> Result<Product, String> {
    let id = new_id();
    let t = now();
    sqlx::query("INSERT INTO products (id,name,sku,brand,category,selling_price,created_at,updated_at) VALUES (?,?,?,?,?,?,?,?)").bind(&id).bind(input.name.trim()).bind(input.sku.trim().to_uppercase()).bind(input.brand).bind(input.category).bind(input.selling_price).bind(&t).bind(&t).execute(&db.0).await.map_err(|e|e.to_string())?;
    sqlx::query_as("SELECT id,name,sku,brand,category,selling_price,currency,active,version FROM products WHERE id=?").bind(id).fetch_one(&db.0).await.map_err(|e|e.to_string())
}
#[tauri::command]
pub async fn local_update_product(
    db: State<'_, LocalDb>,
    id: String,
    input: ProductInput,
) -> Result<Product, String> {
    let t = now();
    sqlx::query("UPDATE products SET name=?,sku=?,brand=?,category=?,selling_price=?,updated_at=?,version=version+1 WHERE id=? AND archived_at IS NULL").bind(input.name.trim()).bind(input.sku.trim().to_uppercase()).bind(input.brand).bind(input.category).bind(input.selling_price).bind(t).bind(&id).execute(&db.0).await.map_err(|e|e.to_string())?;
    sqlx::query_as("SELECT id,name,sku,brand,category,selling_price,currency,active,version FROM products WHERE id=?").bind(id).fetch_one(&db.0).await.map_err(|e|e.to_string())
}
#[tauri::command]
pub async fn local_archive_product(db: State<'_, LocalDb>, id: String) -> Result<(), String> {
    sqlx::query("UPDATE products SET archived_at=?,active=0,updated_at=? WHERE id=?")
        .bind(now())
        .bind(now())
        .bind(id)
        .execute(&db.0)
        .await
        .map(|_| ())
        .map_err(|e| e.to_string())
}
#[tauri::command]
pub async fn local_list_parties(db: State<'_, LocalDb>) -> Result<Vec<Party>, String> {
    sqlx::query_as("SELECT id,display_name,email,phone,active,version FROM parties WHERE archived_at IS NULL ORDER BY display_name").fetch_all(&db.0).await.map_err(|e|e.to_string())
}
#[tauri::command]
pub async fn local_create_party(
    db: State<'_, LocalDb>,
    input: PartyInput,
) -> Result<Party, String> {
    let PartyInput {
        display_name,
        email,
        phone,
        roles: _roles,
    } = input;
    let id = new_id();
    let t = now();
    sqlx::query("INSERT INTO parties (id,display_name,email,phone,created_at,updated_at) VALUES (?,?,?,?,?,?)").bind(&id).bind(display_name.trim()).bind(email).bind(phone).bind(&t).bind(&t).execute(&db.0).await.map_err(|e|e.to_string())?;
    sqlx::query_as("SELECT id,display_name,email,phone,active,version FROM parties WHERE id=?")
        .bind(id)
        .fetch_one(&db.0)
        .await
        .map_err(|e| e.to_string())
}
#[tauri::command]
pub async fn local_update_party(
    db: State<'_, LocalDb>,
    id: String,
    input: PartyInput,
) -> Result<Party, String> {
    let PartyInput {
        display_name,
        email,
        phone,
        roles: _roles,
    } = input;
    sqlx::query("UPDATE parties SET display_name=?,email=?,phone=?,updated_at=?,version=version+1 WHERE id=?").bind(display_name.trim()).bind(email).bind(phone).bind(now()).bind(&id).execute(&db.0).await.map_err(|e|e.to_string())?;
    sqlx::query_as("SELECT id,display_name,email,phone,active,version FROM parties WHERE id=?")
        .bind(id)
        .fetch_one(&db.0)
        .await
        .map_err(|e| e.to_string())
}
#[tauri::command]
pub async fn local_archive_party(db: State<'_, LocalDb>, id: String) -> Result<(), String> {
    sqlx::query("UPDATE parties SET archived_at=?,active=0,updated_at=? WHERE id=?")
        .bind(now())
        .bind(now())
        .bind(id)
        .execute(&db.0)
        .await
        .map(|_| ())
        .map_err(|e| e.to_string())
}
#[tauri::command]
pub async fn local_stock_summary(
    db: State<'_, LocalDb>,
    id: String,
) -> Result<StockSummary, String> {
    let quantities: Vec<String> =
        sqlx::query_scalar("SELECT quantity FROM stock_movements WHERE product_id=?")
            .bind(&id)
            .fetch_all(&db.0)
            .await
            .map_err(|e| e.to_string())?;
    let on = quantities
        .into_iter()
        .try_fold(Decimal::ZERO, |total, quantity| {
            quantity.parse::<Decimal>().map(|value| total + value)
        })
        .map_err(|_| "stored stock quantity is invalid".to_string())?;
    let reserved_quantities: Vec<String> = sqlx::query_scalar(
        "SELECT quantity FROM stock_reservations WHERE product_id=? AND status='active'",
    )
    .bind(&id)
    .fetch_all(&db.0)
    .await
    .map_err(|e| e.to_string())?;
    let reserved = reserved_quantities
        .into_iter()
        .try_fold(Decimal::ZERO, |total, quantity| {
            quantity.parse::<Decimal>().map(|value| total + value)
        })
        .map_err(|_| "stored reservation quantity is invalid".to_string())?;
    let value = on.normalize().to_string();
    let reserved_value = reserved.normalize().to_string();
    Ok(StockSummary {
        product_id: id,
        on_hand: value.clone(),
        reserved: reserved_value,
        available: (on - reserved).normalize().to_string(),
    })
}
#[tauri::command]
pub async fn local_list_stock_movements(
    db: State<'_, LocalDb>,
    id: String,
) -> Result<Vec<StockMovement>, String> {
    sqlx::query_as("SELECT id,product_id,movement_type,quantity,location,unit_cost,source_reference,idempotency_key,created_at FROM stock_movements WHERE product_id=? ORDER BY created_at DESC")
        .bind(id)
        .fetch_all(&db.0)
        .await
        .map_err(|e| e.to_string())
}
#[tauri::command]
pub async fn local_receive_stock(
    db: State<'_, LocalDb>,
    id: String,
    input: ReceiptInput,
) -> Result<(), String> {
    let _: Decimal = input
        .quantity
        .parse()
        .map_err(|_| "quantity must be decimal".to_string())?;
    sqlx::query("INSERT INTO stock_movements (id,product_id,movement_type,quantity,idempotency_key,created_at) VALUES (?,?,?,?,?,?) ON CONFLICT(idempotency_key) DO NOTHING").bind(new_id()).bind(id).bind("receipt").bind(input.quantity).bind(input.idempotency_key).bind(now()).execute(&db.0).await.map(|_|()).map_err(|e|e.to_string())
}
#[tauri::command]
pub async fn local_list_reservations(
    db: State<'_, LocalDb>,
    id: String,
) -> Result<Vec<StockReservation>, String> {
    sqlx::query_as("SELECT id,product_id,quantity,location,purpose,status,source_reference,created_at,updated_at FROM stock_reservations WHERE product_id=? ORDER BY created_at DESC")
        .bind(id)
        .fetch_all(&db.0)
        .await
        .map_err(|e| e.to_string())
}
#[tauri::command]
pub async fn local_reserve_stock(
    db: State<'_, LocalDb>,
    id: String,
    input: ReservationInput,
) -> Result<StockReservation, String> {
    let quantity: Decimal = input
        .quantity
        .parse()
        .map_err(|_| "quantity must be decimal".to_string())?;
    if quantity <= Decimal::ZERO {
        return Err("quantity must be greater than zero".into());
    }
    if input.purpose.trim().is_empty() {
        return Err("purpose is required".into());
    }
    let mut tx = db.0.begin().await.map_err(|e| e.to_string())?;
    let movements: Vec<String> = sqlx::query_scalar("SELECT quantity FROM stock_movements WHERE product_id=?")
        .bind(&id)
        .fetch_all(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;
    let on_hand = movements.into_iter().try_fold(Decimal::ZERO, |total, value| {
        value.parse::<Decimal>().map(|parsed| total + parsed)
    }).map_err(|_| "stored stock quantity is invalid".to_string())?;
    let reservations: Vec<String> = sqlx::query_scalar("SELECT quantity FROM stock_reservations WHERE product_id=? AND status='active'")
        .bind(&id)
        .fetch_all(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;
    let reserved = reservations.into_iter().try_fold(Decimal::ZERO, |total, value| {
        value.parse::<Decimal>().map(|parsed| total + parsed)
    }).map_err(|_| "stored reservation quantity is invalid".to_string())?;
    if on_hand - reserved < quantity {
        return Err("insufficient available stock".into());
    }
    let reservation_id = new_id();
    let timestamp = now();
    sqlx::query("INSERT INTO stock_reservations (id,product_id,quantity,location,purpose,status,source_reference,created_at,updated_at) VALUES (?,?,?,?,?,'active',?,?,?)")
        .bind(&reservation_id)
        .bind(&id)
        .bind(quantity.normalize().to_string())
        .bind(input.location.unwrap_or_else(|| "Unassigned".into()))
        .bind(input.purpose.trim())
        .bind(input.source_reference)
        .bind(&timestamp)
        .bind(&timestamp)
        .execute(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;
    tx.commit().await.map_err(|e| e.to_string())?;
    sqlx::query_as("SELECT id,product_id,quantity,location,purpose,status,source_reference,created_at,updated_at FROM stock_reservations WHERE id=?")
        .bind(reservation_id)
        .fetch_one(&db.0)
        .await
        .map_err(|e| e.to_string())
}
#[tauri::command]
pub async fn local_release_reservation(
    db: State<'_, LocalDb>,
    reservation_id: String,
) -> Result<StockReservation, String> {
    let changed = sqlx::query("UPDATE stock_reservations SET status='released',updated_at=? WHERE id=? AND status='active'")
        .bind(now())
        .bind(&reservation_id)
        .execute(&db.0)
        .await
        .map_err(|e| e.to_string())?;
    if changed.rows_affected() == 0 {
        return Err("active reservation not found".into());
    }
    sqlx::query_as("SELECT id,product_id,quantity,location,purpose,status,source_reference,created_at,updated_at FROM stock_reservations WHERE id=?")
        .bind(reservation_id)
        .fetch_one(&db.0)
        .await
        .map_err(|e| e.to_string())
}
#[tauri::command]
pub async fn local_issue_stock(
    db: State<'_, LocalDb>,
    id: String,
    input: IssueInput,
) -> Result<(), String> {
    let quantity: Decimal = input
        .quantity
        .parse()
        .map_err(|_| "quantity must be decimal".to_string())?;
    if quantity <= Decimal::ZERO {
        return Err("quantity must be greater than zero".into());
    }
    if sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM stock_movements WHERE idempotency_key=?")
        .bind(&input.idempotency_key)
        .fetch_one(&db.0)
        .await
        .map_err(|e| e.to_string())? > 0
    {
        return Ok(());
    }
    let mut tx = db.0.begin().await.map_err(|e| e.to_string())?;
    let movements: Vec<String> = sqlx::query_scalar("SELECT quantity FROM stock_movements WHERE product_id=?")
        .bind(&id).fetch_all(&mut *tx).await.map_err(|e| e.to_string())?;
    let on_hand = movements.into_iter().try_fold(Decimal::ZERO, |total, value| value.parse::<Decimal>().map(|parsed| total + parsed)).map_err(|_| "stored stock quantity is invalid".to_string())?;
    let reservations: Vec<String> = sqlx::query_scalar("SELECT quantity FROM stock_reservations WHERE product_id=? AND status='active'")
        .bind(&id).fetch_all(&mut *tx).await.map_err(|e| e.to_string())?;
    let reserved = reservations.into_iter().try_fold(Decimal::ZERO, |total, value| value.parse::<Decimal>().map(|parsed| total + parsed)).map_err(|_| "stored reservation quantity is invalid".to_string())?;
    if let Some(reservation_id) = input.reservation_id.as_deref() {
        let reservation_quantity: String = sqlx::query_scalar("SELECT quantity FROM stock_reservations WHERE id=? AND product_id=? AND status='active'")
            .bind(reservation_id).bind(&id).fetch_optional(&mut *tx).await.map_err(|e| e.to_string())?.ok_or_else(|| "active reservation not found".to_string())?;
        let reservation_quantity: Decimal = reservation_quantity.parse().map_err(|_| "stored reservation quantity is invalid".to_string())?;
        if quantity > reservation_quantity { return Err("issue exceeds active reservation".into()); }
        let remaining = reservation_quantity - quantity;
        if remaining.is_zero() {
            sqlx::query("UPDATE stock_reservations SET status='fulfilled',updated_at=? WHERE id=?").bind(now()).bind(reservation_id).execute(&mut *tx).await.map_err(|e| e.to_string())?;
        } else {
            sqlx::query("UPDATE stock_reservations SET quantity=?,updated_at=? WHERE id=?").bind(remaining.normalize().to_string()).bind(now()).bind(reservation_id).execute(&mut *tx).await.map_err(|e| e.to_string())?;
        }
    } else if on_hand - reserved < quantity {
        return Err("insufficient available stock".into());
    }
    sqlx::query("INSERT INTO stock_movements (id,product_id,movement_type,quantity,location,source_reference,idempotency_key,created_at) VALUES (?,?,?,?,?,?,?,?)")
        .bind(new_id()).bind(id).bind("issue").bind((-quantity).normalize().to_string()).bind(input.location.unwrap_or_else(|| "Unassigned".into())).bind(input.source_reference).bind(input.idempotency_key).bind(now()).execute(&mut *tx).await.map_err(|e| e.to_string())?;
    tx.commit().await.map_err(|e| e.to_string())
}
#[tauri::command]
pub async fn local_list_jobs(db: State<'_, LocalDb>) -> Result<Vec<RepairJob>, String> {
    sqlx::query_as("SELECT id,job_number,customer_party_id,repair_asset_id,status,priority,client_fault,estimate,intake_at FROM repair_jobs ORDER BY intake_at DESC").fetch_all(&db.0).await.map_err(|e|e.to_string())
}
#[tauri::command]
pub async fn local_create_repair_asset(
    db: State<'_, LocalDb>,
    input: RepairAssetInput,
) -> Result<IdResponse, String> {
    let id = new_id();
    if input.identifier_type != "na"
        && input
            .identifier_value
            .as_deref()
            .unwrap_or("")
            .trim()
            .is_empty()
    {
        return Err("identifier value is required".into());
    };
    sqlx::query("INSERT INTO repair_assets (id,customer_party_id,description,identifier_type,identifier_value,created_at,updated_at) VALUES (?,?,?,?,?,?,?)").bind(&id).bind(input.customer_party_id).bind(input.description).bind(input.identifier_type).bind(input.identifier_value).bind(now()).bind(now()).execute(&db.0).await.map_err(|e|e.to_string())?;
    Ok(IdResponse { id })
}
#[tauri::command]
pub async fn local_create_repair_job(
    db: State<'_, LocalDb>,
    input: RepairJobInput,
) -> Result<RepairJob, String> {
    let id = new_id();
    let number: i64 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(CAST(substr(job_number,5) AS INTEGER)),0)+1 FROM repair_jobs",
    )
    .fetch_one(&db.0)
    .await
    .map_err(|e| e.to_string())?;
    let job_number = format!("JOB-{number:06}");
    let t = now();
    sqlx::query("INSERT INTO repair_jobs (id,job_number,customer_party_id,repair_asset_id,status,priority,client_fault,estimate,intake_at,updated_at) VALUES (?,?,?,?,?,?,?,?,?,?)").bind(&id).bind(&job_number).bind(input.customer_party_id).bind(input.repair_asset_id).bind("draft").bind(input.priority).bind(input.client_fault).bind(input.estimate).bind(&t).bind(&t).execute(&db.0).await.map_err(|e|e.to_string())?;
    sqlx::query(
        "INSERT INTO repair_job_status_history (id,job_id,status,changed_at) VALUES (?,?,?,?)",
    )
    .bind(new_id())
    .bind(&id)
    .bind("draft")
    .bind(&t)
    .execute(&db.0)
    .await
    .map_err(|e| e.to_string())?;
    sqlx::query_as("SELECT id,job_number,customer_party_id,repair_asset_id,status,priority,client_fault,estimate,intake_at FROM repair_jobs WHERE id=?").bind(id).fetch_one(&db.0).await.map_err(|e|e.to_string())
}
#[tauri::command]
pub async fn local_update_job_status(
    db: State<'_, LocalDb>,
    id: String,
    status: String,
) -> Result<RepairJob, String> {
    let t = now();
    sqlx::query("UPDATE repair_jobs SET status=?,updated_at=?,version=version+1 WHERE id=?")
        .bind(&status)
        .bind(&t)
        .bind(&id)
        .execute(&db.0)
        .await
        .map_err(|e| e.to_string())?;
    sqlx::query(
        "INSERT INTO repair_job_status_history (id,job_id,status,changed_at) VALUES (?,?,?,?)",
    )
    .bind(new_id())
    .bind(&id)
    .bind(status)
    .bind(t)
    .execute(&db.0)
    .await
    .map_err(|e| e.to_string())?;
    sqlx::query_as("SELECT id,job_number,customer_party_id,repair_asset_id,status,priority,client_fault,estimate,intake_at FROM repair_jobs WHERE id=?").bind(id).fetch_one(&db.0).await.map_err(|e|e.to_string())
}
#[tauri::command]
pub async fn local_get_business_settings(
    db: State<'_, LocalDb>,
) -> Result<BusinessSettingsInput, String> {
    sqlx::query_as::<_, BusinessSettingsInput>("SELECT business_name,legal_name,trading_name,abn,email,phone,address,currency,timezone,default_tax_code,default_tax_rate,logo_data_url FROM business_settings WHERE id=1").fetch_one(&db.0).await.map_err(|e|e.to_string())
}
#[tauri::command]
pub async fn local_save_business_settings(
    db: State<'_, LocalDb>,
    input: BusinessSettingsInput,
) -> Result<BusinessSettingsInput, String> {
    sqlx::query("UPDATE business_settings SET business_name=?,legal_name=?,trading_name=?,abn=?,email=?,phone=?,address=?,currency=?,timezone=?,default_tax_code=?,default_tax_rate=?,logo_data_url=?,updated_at=? WHERE id=1").bind(&input.business_name).bind(&input.legal_name).bind(&input.trading_name).bind(&input.abn).bind(&input.email).bind(&input.phone).bind(&input.address).bind(&input.currency).bind(&input.timezone).bind(&input.default_tax_code).bind(&input.default_tax_rate).bind(&input.logo_data_url).bind(now()).execute(&db.0).await.map_err(|e|e.to_string())?;
    Ok(input)
}

#[tauri::command]
pub async fn local_list_product_photos(
    db: State<'_, LocalDb>,
    product_id: String,
) -> Result<Vec<ProductPhoto>, String> {
    sqlx::query_as("SELECT id,product_id,data_url,caption,primary_photo,publication_approved,created_at FROM product_photos WHERE product_id=? ORDER BY primary_photo DESC,created_at")
        .bind(product_id)
        .fetch_all(&db.0)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn local_add_product_photo(
    db: State<'_, LocalDb>,
    product_id: String,
    input: ProductPhotoInput,
) -> Result<ProductPhoto, String> {
    validate_image_data(&input.data_url)?;
    let photo_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM product_photos WHERE product_id=?")
        .bind(&product_id)
        .fetch_one(&db.0)
        .await
        .map_err(|e| e.to_string())?;
    if photo_count >= 6 {
        return Err("a product can have up to 6 photos".into());
    }
    let timestamp = now();
    if input.primary_photo {
        sqlx::query("UPDATE product_photos SET primary_photo=0 WHERE product_id=?")
            .bind(&product_id)
            .execute(&db.0)
            .await
            .map_err(|e| e.to_string())?;
    }
    let id = new_id();
    sqlx::query("INSERT INTO product_photos (id,product_id,data_url,caption,primary_photo,created_at) VALUES (?,?,?,?,?,?)")
        .bind(&id)
        .bind(&product_id)
        .bind(&input.data_url)
        .bind(input.caption)
        .bind(i64::from(input.primary_photo))
        .bind(&timestamp)
        .execute(&db.0)
        .await
        .map_err(|e| e.to_string())?;
    sqlx::query_as("SELECT id,product_id,data_url,caption,primary_photo,publication_approved,created_at FROM product_photos WHERE id=?")
        .bind(id)
        .fetch_one(&db.0)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn local_list_refurbishment_jobs(
    db: State<'_, LocalDb>,
) -> Result<Vec<RefurbishmentJob>, String> {
    sqlx::query_as("SELECT id,job_number,product_id,status,priority,fault,estimate,internal_notes,intake_at,version,updated_at FROM refurbishment_jobs ORDER BY updated_at DESC")
        .fetch_all(&db.0)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn local_create_refurbishment_job(
    db: State<'_, LocalDb>,
    input: RefurbishmentJobInput,
) -> Result<RefurbishmentJob, String> {
    if input.fault.trim().is_empty() {
        return Err("repair description is required".into());
    }
    let estimate = input
        .estimate
        .as_deref()
        .map(|value| value.parse::<Decimal>().map(|parsed| parsed.normalize().to_string()))
        .transpose()
        .map_err(|_| "estimate must be decimal".to_string())?;
    let next_number: i64 = sqlx::query_scalar("SELECT COALESCE(MAX(CAST(substr(job_number,5) AS INTEGER)),0)+1 FROM refurbishment_jobs")
        .fetch_one(&db.0)
        .await
        .map_err(|e| e.to_string())?;
    let id = new_id();
    let timestamp = now();
    let number = format!("REF-{next_number:06}");
    sqlx::query("INSERT INTO refurbishment_jobs (id,job_number,product_id,status,priority,fault,estimate,internal_notes,intake_at,updated_at) VALUES (?,?,?,'draft',?,?,?,?,?,?)")
        .bind(&id)
        .bind(&number)
        .bind(input.product_id)
        .bind(input.priority)
        .bind(input.fault.trim())
        .bind(estimate)
        .bind(input.internal_notes)
        .bind(&timestamp)
        .bind(&timestamp)
        .execute(&db.0)
        .await
        .map_err(|e| e.to_string())?;
    sqlx::query_as("SELECT id,job_number,product_id,status,priority,fault,estimate,internal_notes,intake_at,version,updated_at FROM refurbishment_jobs WHERE id=?")
        .bind(id)
        .fetch_one(&db.0)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn local_update_refurbishment_status(
    db: State<'_, LocalDb>,
    id: String,
    status: String,
) -> Result<RefurbishmentJob, String> {
    let allowed = ["draft", "diagnosing", "repairing", "testing", "ready_for_sale", "completed", "cancelled"];
    if !allowed.contains(&status.as_str()) {
        return Err("invalid refurbishment status".into());
    }
    sqlx::query("UPDATE refurbishment_jobs SET status=?,updated_at=?,version=version+1 WHERE id=?")
        .bind(status)
        .bind(now())
        .bind(&id)
        .execute(&db.0)
        .await
        .map_err(|e| e.to_string())?;
    sqlx::query_as("SELECT id,job_number,product_id,status,priority,fault,estimate,internal_notes,intake_at,version,updated_at FROM refurbishment_jobs WHERE id=?")
        .bind(id)
        .fetch_one(&db.0)
        .await
        .map_err(|e| e.to_string())
}

fn validate_image_data(data_url: &str) -> Result<(), String> {
    if data_url.len() > 8 * 1024 * 1024 {
        return Err("image must be 8 MB or smaller".into());
    }
    if !(data_url.starts_with("data:image/jpeg;base64,")
        || data_url.starts_with("data:image/png;base64,")
        || data_url.starts_with("data:image/webp;base64,"))
    {
        return Err("only JPEG, PNG or WebP images are supported".into());
    }
    Ok(())
}

#[tauri::command]
pub async fn local_list_purchase_orders(
    db: State<'_, LocalDb>,
) -> Result<Vec<PurchaseOrder>, String> {
    sqlx::query_as("SELECT id,order_number,supplier_party_id,order_date,status,currency,notes,version,created_at,updated_at FROM purchase_orders ORDER BY order_date DESC,order_number DESC").fetch_all(&db.0).await.map_err(|e| e.to_string())
}
#[tauri::command]
pub async fn local_get_purchase_order(
    db: State<'_, LocalDb>,
    id: String,
) -> Result<PurchaseOrderDetail, String> {
    let order: PurchaseOrder=sqlx::query_as("SELECT id,order_number,supplier_party_id,order_date,status,currency,notes,version,created_at,updated_at FROM purchase_orders WHERE id=?").bind(&id).fetch_optional(&db.0).await.map_err(|e|e.to_string())?.ok_or_else(||"purchase order not found".to_string())?;
    let lines=sqlx::query_as("SELECT id,purchase_order_id,product_id,description,supplier_item_number,quantity,unit_cost,tax_rate,received_quantity,created_at FROM purchase_order_lines WHERE purchase_order_id=? ORDER BY created_at").bind(&id).fetch_all(&db.0).await.map_err(|e|e.to_string())?;
    Ok(PurchaseOrderDetail {
        id: order.id,
        order_number: order.order_number,
        supplier_party_id: order.supplier_party_id,
        order_date: order.order_date,
        status: order.status,
        currency: order.currency,
        notes: order.notes,
        version: order.version,
        created_at: order.created_at,
        updated_at: order.updated_at,
        lines,
    })
}
#[tauri::command]
pub async fn local_create_purchase_order(
    db: State<'_, LocalDb>,
    input: PurchaseOrderInput,
) -> Result<PurchaseOrderDetail, String> {
    if input.lines.is_empty() {
        return Err("at least one purchase line is required".into());
    };
    for line in &input.lines {
        let quantity: Decimal = line
            .quantity
            .parse()
            .map_err(|_| "line quantity must be decimal".to_string())?;
        let unit_cost: Decimal = line
            .unit_cost
            .parse()
            .map_err(|_| "unit cost must be decimal".to_string())?;
        if quantity <= Decimal::ZERO {
            return Err("line quantity must be greater than zero".into());
        };
        if unit_cost < Decimal::ZERO {
            return Err("unit cost cannot be negative".into());
        };
        if line
            .tax_rate
            .as_deref()
            .unwrap_or("0")
            .parse::<Decimal>()
            .map_err(|_| "tax rate must be decimal".to_string())?
            < Decimal::ZERO
        {
            return Err("tax rate cannot be negative".into());
        }
    }
    let mut tx = db.0.begin().await.map_err(|e| e.to_string())?;
    let id = new_id();
    let sequence: i64 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(CAST(substr(order_number,4) AS INTEGER)),0)+1 FROM purchase_orders",
    )
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| e.to_string())?;
    let order_number = format!("PO-{sequence:06}");
    let t = now();
    sqlx::query("INSERT INTO purchase_orders (id,order_number,supplier_party_id,order_date,status,currency,notes,created_at,updated_at) VALUES (?,?,?,?,?,?,?,?,?)").bind(&id).bind(&order_number).bind(&input.supplier_party_id).bind(&t).bind("draft").bind(input.currency.unwrap_or_else(||"AUD".into()).to_uppercase()).bind(input.notes).bind(&t).bind(&t).execute(&mut *tx).await.map_err(|e|e.to_string())?;
    for line in input.lines {
        sqlx::query("INSERT INTO purchase_order_lines (id,purchase_order_id,product_id,description,supplier_item_number,quantity,unit_cost,tax_rate,created_at) VALUES (?,?,?,?,?,?,?,?,?)").bind(new_id()).bind(&id).bind(line.product_id).bind(line.description.trim()).bind(line.supplier_item_number).bind(line.quantity).bind(line.unit_cost).bind(line.tax_rate.unwrap_or_else(||"0".into())).bind(&t).execute(&mut *tx).await.map_err(|e|e.to_string())?;
    }
    tx.commit().await.map_err(|e| e.to_string())?;
    local_get_purchase_order(db, id).await
}

#[tauri::command]
pub async fn local_receive_purchase_order(
    db: State<'_, LocalDb>,
    id: String,
    input: PurchaseReceiptInput,
) -> Result<PurchaseOrderDetail, String> {
    let quantity: Decimal = input
        .quantity
        .parse()
        .map_err(|_| "received quantity must be decimal".to_string())?;
    if quantity <= Decimal::ZERO {
        return Err("received quantity must be greater than zero".into());
    }
    if let Some(source_reference) = sqlx::query_scalar::<_, Option<String>>(
        "SELECT source_reference FROM stock_movements WHERE idempotency_key=?",
    )
    .bind(&input.idempotency_key)
    .fetch_optional(&db.0)
    .await
    .map_err(|e| e.to_string())?
    {
        let existing_id: String =
            sqlx::query_scalar("SELECT id FROM purchase_orders WHERE order_number=?")
                .bind(source_reference.ok_or_else(|| {
                    "idempotency key already belongs to another stock receipt".to_string()
                })?)
                .fetch_one(&db.0)
                .await
                .map_err(|e| e.to_string())?;
        return local_get_purchase_order(db, existing_id).await;
    }
    let mut tx = db.0.begin().await.map_err(|e| e.to_string())?;
    let order: PurchaseOrder = sqlx::query_as("SELECT id,order_number,supplier_party_id,order_date,status,currency,notes,version,created_at,updated_at FROM purchase_orders WHERE id=?").bind(&id).fetch_optional(&mut *tx).await.map_err(|e| e.to_string())?.ok_or_else(|| "purchase order not found".to_string())?;
    if order.status == "cancelled" {
        return Err("cancelled purchase orders cannot be received".into());
    }
    let line: PurchaseOrderLine = sqlx::query_as("SELECT id,purchase_order_id,product_id,description,supplier_item_number,quantity,unit_cost,tax_rate,received_quantity,created_at FROM purchase_order_lines WHERE id=? AND purchase_order_id=?").bind(&input.line_id).bind(&id).fetch_optional(&mut *tx).await.map_err(|e| e.to_string())?.ok_or_else(|| "purchase order line not found".to_string())?;
    let ordered: Decimal = line
        .quantity
        .parse()
        .map_err(|_| "stored line quantity is invalid".to_string())?;
    let received: Decimal = line
        .received_quantity
        .parse()
        .map_err(|_| "stored received quantity is invalid".to_string())?;
    if quantity > ordered - received {
        return Err("received quantity exceeds the remaining ordered quantity".into());
    }
    let unit_cost = input
        .unit_cost
        .as_deref()
        .unwrap_or(&line.unit_cost)
        .parse::<Decimal>()
        .map_err(|_| "unit cost must be decimal".to_string())?;
    if unit_cost < Decimal::ZERO {
        return Err("unit cost cannot be negative".into());
    }
    sqlx::query("INSERT INTO stock_movements (id,product_id,movement_type,quantity,idempotency_key,created_at,location,unit_cost,source_reference) VALUES (?,?,?,?,?,?,?,?,?)").bind(new_id()).bind(&line.product_id).bind("receipt").bind(quantity.normalize().to_string()).bind(&input.idempotency_key).bind(now()).bind(input.location.unwrap_or_else(|| "Unassigned".into())).bind(unit_cost.normalize().to_string()).bind(&order.order_number).execute(&mut *tx).await.map_err(|e| e.to_string())?;
    let new_received = (received + quantity).normalize().to_string();
    sqlx::query("UPDATE purchase_order_lines SET received_quantity=? WHERE id=?")
        .bind(new_received)
        .bind(&input.line_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;
    let unreceived: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM purchase_order_lines WHERE purchase_order_id=? AND CAST(received_quantity AS NUMERIC) < CAST(quantity AS NUMERIC)").bind(&id).fetch_one(&mut *tx).await.map_err(|e| e.to_string())?;
    let received_lines: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM purchase_order_lines WHERE purchase_order_id=? AND CAST(received_quantity AS NUMERIC) > 0").bind(&id).fetch_one(&mut *tx).await.map_err(|e| e.to_string())?;
    let status = if unreceived > 0 {
        if received_lines > 0 {
            "partially_received"
        } else {
            order.status.as_str()
        }
    } else {
        "received"
    };
    sqlx::query("UPDATE purchase_orders SET status=?,updated_at=?,version=version+1 WHERE id=?")
        .bind(status)
        .bind(now())
        .bind(&id)
        .execute(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;
    tx.commit().await.map_err(|e| e.to_string())?;
    local_get_purchase_order(db, id).await
}
