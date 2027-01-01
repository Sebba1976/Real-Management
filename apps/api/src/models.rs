use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Product {
    pub id: Uuid,
    pub name: String,
    pub sku: String,
    pub brand: Option<String>,
    pub model_part_number: Option<String>,
    pub category: Option<String>,
    pub description: Option<String>,
    pub unit_of_measure: String,
    pub condition: String,
    pub selling_price: Decimal,
    pub currency: String,
    pub tax_code: Option<String>,
    pub tax_override_rate: Option<Decimal>,
    pub active: bool,
    pub archived_at: Option<DateTime<Utc>>,
    pub version: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct ProductInput {
    pub name: String,
    pub sku: String,
    pub brand: Option<String>,
    pub model_part_number: Option<String>,
    pub category: Option<String>,
    pub description: Option<String>,
    pub unit_of_measure: Option<String>,
    pub condition: Option<String>,
    pub selling_price: Option<Decimal>,
    pub currency: Option<String>,
    pub tax_code: Option<String>,
    pub tax_override_rate: Option<Decimal>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct ProductPhoto {
    pub id: Uuid,
    pub product_id: Uuid,
    pub data_url: String,
    pub caption: Option<String>,
    pub primary_photo: bool,
    pub publication_approved: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct ProductPhotoInput {
    pub data_url: String,
    pub caption: Option<String>,
    pub primary_photo: bool,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Party {
    pub id: Uuid,
    pub display_name: String,
    pub legal_name: Option<String>,
    pub trading_name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub abn: Option<String>,
    pub currency: String,
    pub tax_code: Option<String>,
    pub notes: Option<String>,
    pub active: bool,
    pub archived_at: Option<DateTime<Utc>>,
    pub version: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct PartyInput {
    pub display_name: String,
    pub legal_name: Option<String>,
    pub trading_name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub abn: Option<String>,
    pub currency: Option<String>,
    pub tax_code: Option<String>,
    pub notes: Option<String>,
    pub roles: Vec<String>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct ProductSupplier {
    pub id: Uuid,
    pub product_id: Uuid,
    pub supplier_party_id: Uuid,
    pub supplier_item_number: Option<String>,
    pub cost: Decimal,
    pub currency: String,
    pub preferred: bool,
    pub pack_size: Decimal,
    pub minimum_order_quantity: Decimal,
    pub lead_time_days: Option<i32>,
    pub cost_updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct ProductSupplierInput {
    pub supplier_party_id: Uuid,
    pub supplier_item_number: Option<String>,
    pub cost: Decimal,
    pub currency: Option<String>,
    pub preferred: Option<bool>,
    pub pack_size: Option<Decimal>,
    pub minimum_order_quantity: Option<Decimal>,
    pub lead_time_days: Option<i32>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct StockMovement {
    pub id: Uuid,
    pub product_id: Uuid,
    pub movement_type: String,
    pub quantity: Decimal,
    pub location: String,
    pub unit_cost: Option<Decimal>,
    pub source_reference: Option<String>,
    pub idempotency_key: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct StockReservation {
    pub id: Uuid,
    pub product_id: Uuid,
    pub quantity: Decimal,
    pub location: String,
    pub purpose: String,
    pub status: String,
    pub source_reference: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct StockSummary {
    pub product_id: Uuid,
    pub on_hand: Decimal,
    pub reserved: Decimal,
    pub available: Decimal,
}

#[derive(Debug, Deserialize)]
pub struct ReceiptInput {
    pub quantity: Decimal,
    pub location: Option<String>,
    pub unit_cost: Option<Decimal>,
    pub source_reference: Option<String>,
    pub idempotency_key: String,
}

#[derive(Debug, Deserialize)]
pub struct ReservationInput {
    pub quantity: Decimal,
    pub location: Option<String>,
    pub purpose: String,
    pub source_reference: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct IssueInput {
    pub quantity: Decimal,
    pub reservation_id: Option<Uuid>,
    pub location: Option<String>,
    pub source_reference: Option<String>,
    pub idempotency_key: String,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct RepairAsset {
    pub id: Uuid,
    pub customer_party_id: Uuid,
    pub product_id: Option<Uuid>,
    pub description: String,
    pub brand: Option<String>,
    pub model: Option<String>,
    pub identifier_type: String,
    pub identifier_value: Option<String>,
    pub intake_condition: Option<String>,
    pub accessories: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct RepairAssetInput {
    pub customer_party_id: Uuid,
    pub product_id: Option<Uuid>,
    pub description: String,
    pub brand: Option<String>,
    pub model: Option<String>,
    pub identifier_type: String,
    pub identifier_value: Option<String>,
    pub intake_condition: Option<String>,
    pub accessories: Option<String>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct RepairJob {
    pub id: Uuid,
    pub job_number: String,
    pub customer_party_id: Uuid,
    pub repair_asset_id: Uuid,
    pub intake_at: DateTime<Utc>,
    pub promised_at: Option<DateTime<Utc>>,
    pub technician_party_id: Option<Uuid>,
    pub priority: String,
    pub status: String,
    pub client_fault: String,
    pub observations: Option<String>,
    pub estimate: Option<Decimal>,
    pub customer_approved: Option<bool>,
    pub agreed_estimate: Option<Decimal>,
    pub internal_notes: Option<String>,
    pub customer_notes: Option<String>,
    pub version: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct RepairJobInput {
    pub customer_party_id: Uuid,
    pub repair_asset_id: Uuid,
    pub promised_at: Option<DateTime<Utc>>,
    pub technician_party_id: Option<Uuid>,
    pub priority: Option<String>,
    pub client_fault: String,
    pub observations: Option<String>,
    pub estimate: Option<Decimal>,
    pub customer_approved: Option<bool>,
    pub agreed_estimate: Option<Decimal>,
    pub internal_notes: Option<String>,
    pub customer_notes: Option<String>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct RefurbishmentJob {
    pub id: Uuid,
    pub job_number: String,
    pub product_id: Uuid,
    pub status: String,
    pub priority: String,
    pub fault: String,
    pub estimate: Option<Decimal>,
    pub internal_notes: Option<String>,
    pub intake_at: DateTime<Utc>,
    pub version: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct RefurbishmentJobInput {
    pub product_id: Uuid,
    pub fault: String,
    pub priority: Option<String>,
    pub estimate: Option<Decimal>,
    pub internal_notes: Option<String>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct RepairJobStatusHistory {
    pub id: Uuid,
    pub job_id: Uuid,
    pub status: String,
    pub note: Option<String>,
    pub changed_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct StatusInput {
    pub status: String,
    pub note: Option<String>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct PurchaseOrder {
    pub id: Uuid,
    pub order_number: String,
    pub supplier_party_id: Uuid,
    pub order_date: DateTime<Utc>,
    pub status: String,
    pub currency: String,
    pub notes: Option<String>,
    pub version: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct PurchaseOrderLine {
    pub id: Uuid,
    pub purchase_order_id: Uuid,
    pub product_id: Uuid,
    pub description: String,
    pub supplier_item_number: Option<String>,
    pub quantity: Decimal,
    pub unit_cost: Decimal,
    pub tax_rate: Decimal,
    pub received_quantity: Decimal,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct PurchaseOrderDetail {
    #[serde(flatten)]
    pub order: PurchaseOrder,
    pub lines: Vec<PurchaseOrderLine>,
}

#[derive(Debug, Deserialize)]
pub struct PurchaseOrderInput {
    pub supplier_party_id: Uuid,
    pub currency: Option<String>,
    pub notes: Option<String>,
    pub lines: Vec<PurchaseOrderLineInput>,
}

#[derive(Debug, Deserialize)]
pub struct PurchaseOrderLineInput {
    pub product_id: Uuid,
    pub description: String,
    pub supplier_item_number: Option<String>,
    pub quantity: Decimal,
    pub unit_cost: Decimal,
    pub tax_rate: Option<Decimal>,
}

#[derive(Debug, Deserialize)]
pub struct PurchaseReceiptInput {
    pub line_id: Uuid,
    pub quantity: Decimal,
    pub location: Option<String>,
    pub unit_cost: Option<Decimal>,
    pub idempotency_key: String,
}
