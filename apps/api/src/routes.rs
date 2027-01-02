use axum::{
    extract::{Path, State},
    routing::{get, post},
    Json, Router,
};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    models::{
        IssueInput, Party, PartyInput, Product, ProductInput, ProductPhoto, ProductPhotoInput,
        ProductSupplier, ProductSupplierInput, PurchaseOrder, PurchaseOrderDetail,
        PurchaseOrderInput, PurchaseOrderLine, PurchaseReceiptInput, ReceiptInput,
        RefurbishmentJob, RefurbishmentJobInput, RepairAsset, RepairAssetInput, RepairJob,
        RepairJobInput, RepairJobStatusHistory, ReservationInput, StatusInput, StockMovement,
        StockReservation, StockSummary,
    },
    parse_uuid, ApiError, AppState,
};

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/v1/products", get(list_products).post(create_product))
        .route(
            "/api/v1/products/{id}",
            get(get_product).put(update_product).delete(archive_product),
        )
        .route(
            "/api/v1/products/{id}/suppliers",
            get(list_product_suppliers).post(add_product_supplier),
        )
        .route("/api/v1/products/{id}/stock", get(stock_summary))
        .route(
            "/api/v1/products/{id}/stock/movements",
            get(list_stock_movements),
        )
        .route("/api/v1/products/{id}/stock/receipts", post(receive_stock))
        .route(
            "/api/v1/products/{id}/photos",
            get(list_product_photos).post(add_product_photo),
        )
        .route(
            "/api/v1/products/{id}/stock/reservations",
            get(list_reservations).post(reserve_stock),
        )
        .route("/api/v1/products/{id}/stock/issues", post(issue_stock))
        .route(
            "/api/v1/stock/reservations/{reservation_id}/release",
            post(release_reservation),
        )
        .route("/api/v1/parties", get(list_parties).post(create_party))
        .route(
            "/api/v1/parties/{id}",
            get(get_party).put(update_party).delete(archive_party),
        )
        .route(
            "/api/v1/repair-assets",
            get(list_repair_assets).post(create_repair_asset),
        )
        .route(
            "/api/v1/repair-jobs",
            get(list_repair_jobs).post(create_repair_job),
        )
        .route(
            "/api/v1/repair-jobs/{id}",
            get(get_repair_job).put(update_repair_job),
        )
        .route("/api/v1/repair-jobs/{id}/status", post(update_job_status))
        .route("/api/v1/repair-jobs/{id}/history", get(list_job_history))
        .route(
            "/api/v1/refurbishment-jobs",
            get(list_refurbishment_jobs).post(create_refurbishment_job),
        )
        .route(
            "/api/v1/refurbishment-jobs/{id}/status",
            post(update_refurbishment_status),
        )
        .route(
            "/api/v1/purchase-orders",
            get(list_purchase_orders).post(create_purchase_order),
        )
        .route("/api/v1/purchase-orders/{id}", get(get_purchase_order))
        .route(
            "/api/v1/purchase-orders/{id}/receive",
            post(receive_purchase_order),
        )
        .with_state(state)
}

async fn health(State(pool): State<PgPool>) -> Result<Json<serde_json::Value>, ApiError> {
    sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(&pool)
        .await?;
    Ok(Json(
        serde_json::json!({ "status": "ok", "service": "real-management-api" }),
    ))
}

async fn list_products(State(pool): State<PgPool>) -> Result<Json<Vec<Product>>, ApiError> {
    let rows = sqlx::query_as::<_, Product>(
        "SELECT * FROM products WHERE archived_at IS NULL ORDER BY name, sku",
    )
    .fetch_all(&pool)
    .await?;
    Ok(Json(rows))
}

async fn get_product(
    Path(id): Path<String>,
    State(pool): State<PgPool>,
) -> Result<Json<Product>, ApiError> {
    let id = parse_uuid(&id)?;
    sqlx::query_as::<_, Product>("SELECT * FROM products WHERE id = $1 AND archived_at IS NULL")
        .bind(id)
        .fetch_optional(&pool)
        .await?
        .map(Json)
        .ok_or(ApiError::NotFound)
}

async fn create_product(
    State(pool): State<PgPool>,
    Json(input): Json<ProductInput>,
) -> Result<Json<Product>, ApiError> {
    let name = required(input.name, "name")?;
    let sku = required(input.sku, "sku")?.to_uppercase();
    let product = sqlx::query_as::<_, Product>("INSERT INTO products (id, name, sku, brand, model_part_number, category, description, unit_of_measure, condition, selling_price, currency, tax_code, tax_override_rate) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13) RETURNING *")
        .bind(Uuid::new_v4()).bind(name).bind(sku).bind(input.brand).bind(input.model_part_number).bind(input.category).bind(input.description)
        .bind(input.unit_of_measure.unwrap_or_else(|| "each".into())).bind(input.condition.unwrap_or_else(|| "new".into()))
        .bind(input.selling_price.unwrap_or_default()).bind(input.currency.unwrap_or_else(|| "AUD".into()).to_uppercase())
        .bind(input.tax_code).bind(input.tax_override_rate).fetch_one(&pool).await?;
    Ok(Json(product))
}

async fn update_product(
    Path(id): Path<String>,
    State(pool): State<PgPool>,
    Json(input): Json<ProductInput>,
) -> Result<Json<Product>, ApiError> {
    let id = parse_uuid(&id)?;
    let name = required(input.name, "name")?;
    let sku = required(input.sku, "sku")?.to_uppercase();
    let product = sqlx::query_as::<_, Product>("UPDATE products SET name=$2, sku=$3, brand=$4, model_part_number=$5, category=$6, description=$7, unit_of_measure=$8, condition=$9, selling_price=$10, currency=$11, tax_code=$12, tax_override_rate=$13, updated_at=NOW(), version=version+1 WHERE id=$1 AND archived_at IS NULL RETURNING *")
        .bind(id).bind(name).bind(sku).bind(input.brand).bind(input.model_part_number).bind(input.category).bind(input.description)
        .bind(input.unit_of_measure.unwrap_or_else(|| "each".into())).bind(input.condition.unwrap_or_else(|| "new".into()))
        .bind(input.selling_price.unwrap_or_default()).bind(input.currency.unwrap_or_else(|| "AUD".into()).to_uppercase())
        .bind(input.tax_code).bind(input.tax_override_rate).fetch_optional(&pool).await?;
    product.map(Json).ok_or(ApiError::NotFound)
}

async fn archive_product(
    Path(id): Path<String>,
    State(pool): State<PgPool>,
) -> Result<Json<serde_json::Value>, ApiError> {
    archive(&pool, "products", &parse_uuid(&id)?).await?;
    Ok(Json(serde_json::json!({ "archived": true })))
}

async fn list_product_photos(
    Path(id): Path<String>,
    State(pool): State<PgPool>,
) -> Result<Json<Vec<ProductPhoto>>, ApiError> {
    let rows = sqlx::query_as::<_, ProductPhoto>(
        "SELECT * FROM product_photos WHERE product_id=$1 ORDER BY primary_photo DESC,created_at",
    )
    .bind(parse_uuid(&id)?)
    .fetch_all(&pool)
    .await?;
    Ok(Json(rows))
}

async fn add_product_photo(
    Path(id): Path<String>,
    State(pool): State<PgPool>,
    Json(input): Json<ProductPhotoInput>,
) -> Result<Json<ProductPhoto>, ApiError> {
    validate_image_data(&input.data_url)?;
    let product_id = parse_uuid(&id)?;
    let mut tx = pool.begin().await?;
    let photo_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM product_photos WHERE product_id=$1")
            .bind(product_id)
            .fetch_one(&mut *tx)
            .await?;
    if photo_count >= 6 {
        return Err(ApiError::InvalidInput(
            "a product can have up to 6 photos".into(),
        ));
    }
    if input.primary_photo {
        sqlx::query("UPDATE product_photos SET primary_photo=FALSE WHERE product_id=$1")
            .bind(product_id)
            .execute(&mut *tx)
            .await?;
    }
    let row = sqlx::query_as::<_, ProductPhoto>("INSERT INTO product_photos (id,product_id,data_url,caption,primary_photo) VALUES ($1,$2,$3,$4,$5) RETURNING *")
        .bind(Uuid::new_v4()).bind(product_id).bind(input.data_url).bind(input.caption).bind(input.primary_photo).fetch_one(&mut *tx).await?;
    tx.commit().await?;
    Ok(Json(row))
}

async fn list_parties(State(pool): State<PgPool>) -> Result<Json<Vec<Party>>, ApiError> {
    let rows = sqlx::query_as::<_, Party>(
        "SELECT * FROM parties WHERE archived_at IS NULL ORDER BY display_name",
    )
    .fetch_all(&pool)
    .await?;
    Ok(Json(rows))
}

async fn get_party(
    Path(id): Path<String>,
    State(pool): State<PgPool>,
) -> Result<Json<Party>, ApiError> {
    let id = parse_uuid(&id)?;
    sqlx::query_as::<_, Party>("SELECT * FROM parties WHERE id = $1 AND archived_at IS NULL")
        .bind(id)
        .fetch_optional(&pool)
        .await?
        .map(Json)
        .ok_or(ApiError::NotFound)
}

async fn create_party(
    State(pool): State<PgPool>,
    Json(input): Json<PartyInput>,
) -> Result<Json<Party>, ApiError> {
    let party = save_party(&pool, Uuid::new_v4(), input, false).await?;
    Ok(Json(party))
}

async fn update_party(
    Path(id): Path<String>,
    State(pool): State<PgPool>,
    Json(input): Json<PartyInput>,
) -> Result<Json<Party>, ApiError> {
    let id = parse_uuid(&id)?;
    let party = save_party(&pool, id, input, true).await?;
    Ok(Json(party))
}

async fn archive_party(
    Path(id): Path<String>,
    State(pool): State<PgPool>,
) -> Result<Json<serde_json::Value>, ApiError> {
    archive(&pool, "parties", &parse_uuid(&id)?).await?;
    Ok(Json(serde_json::json!({ "archived": true })))
}

async fn list_product_suppliers(
    Path(id): Path<String>,
    State(pool): State<PgPool>,
) -> Result<Json<Vec<ProductSupplier>>, ApiError> {
    let product_id = parse_uuid(&id)?;
    let rows = sqlx::query_as::<_, ProductSupplier>(
        "SELECT * FROM product_suppliers WHERE product_id=$1 ORDER BY preferred DESC, cost",
    )
    .bind(product_id)
    .fetch_all(&pool)
    .await?;
    Ok(Json(rows))
}

async fn add_product_supplier(
    Path(id): Path<String>,
    State(pool): State<PgPool>,
    Json(input): Json<ProductSupplierInput>,
) -> Result<Json<ProductSupplier>, ApiError> {
    let row = sqlx::query_as::<_, ProductSupplier>("INSERT INTO product_suppliers (id, product_id, supplier_party_id, supplier_item_number, cost, currency, preferred, pack_size, minimum_order_quantity, lead_time_days, cost_updated_at) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,NOW()) RETURNING *")
        .bind(Uuid::new_v4()).bind(parse_uuid(&id)?).bind(input.supplier_party_id).bind(input.supplier_item_number).bind(input.cost)
        .bind(input.currency.unwrap_or_else(|| "AUD".into()).to_uppercase()).bind(input.preferred.unwrap_or(false))
        .bind(input.pack_size.unwrap_or_default()).bind(input.minimum_order_quantity.unwrap_or_default()).bind(input.lead_time_days)
        .fetch_one(&pool).await?;
    Ok(Json(row))
}

async fn stock_summary(
    Path(id): Path<String>,
    State(pool): State<PgPool>,
) -> Result<Json<StockSummary>, ApiError> {
    let product_id = parse_uuid(&id)?;
    let summary = sqlx::query_as::<_, StockSummary>("SELECT $1::uuid AS product_id, COALESCE((SELECT SUM(quantity) FROM stock_movements WHERE product_id=$1), 0) AS on_hand, COALESCE((SELECT SUM(quantity) FROM stock_reservations WHERE product_id=$1 AND status='active'), 0) AS reserved, COALESCE((SELECT SUM(quantity) FROM stock_movements WHERE product_id=$1), 0) - COALESCE((SELECT SUM(quantity) FROM stock_reservations WHERE product_id=$1 AND status='active'), 0) AS available")
        .bind(product_id).fetch_one(&pool).await?;
    Ok(Json(summary))
}

async fn list_stock_movements(
    Path(id): Path<String>,
    State(pool): State<PgPool>,
) -> Result<Json<Vec<StockMovement>>, ApiError> {
    let rows = sqlx::query_as::<_, StockMovement>(
        "SELECT * FROM stock_movements WHERE product_id=$1 ORDER BY created_at DESC",
    )
    .bind(parse_uuid(&id)?)
    .fetch_all(&pool)
    .await?;
    Ok(Json(rows))
}

async fn receive_stock(
    Path(id): Path<String>,
    State(pool): State<PgPool>,
    Json(input): Json<ReceiptInput>,
) -> Result<Json<StockMovement>, ApiError> {
    if input.quantity <= rust_decimal::Decimal::ZERO {
        return Err(ApiError::InvalidInput(
            "quantity must be greater than zero".into(),
        ));
    }
    let product_id = parse_uuid(&id)?;
    let row = sqlx::query_as::<_, StockMovement>("INSERT INTO stock_movements (id, product_id, movement_type, quantity, location, unit_cost, source_reference, idempotency_key) VALUES ($1,$2,'receipt',$3,$4,$5,$6,$7) ON CONFLICT (idempotency_key) DO UPDATE SET id=stock_movements.id RETURNING *")
        .bind(Uuid::new_v4()).bind(product_id).bind(input.quantity).bind(input.location.unwrap_or_else(|| "Unassigned".into())).bind(input.unit_cost).bind(input.source_reference).bind(input.idempotency_key)
        .fetch_one(&pool).await?;
    Ok(Json(row))
}

async fn reserve_stock(
    Path(id): Path<String>,
    State(pool): State<PgPool>,
    Json(input): Json<ReservationInput>,
) -> Result<Json<StockReservation>, ApiError> {
    if input.quantity <= rust_decimal::Decimal::ZERO {
        return Err(ApiError::InvalidInput(
            "quantity must be greater than zero".into(),
        ));
    }
    let product_id = parse_uuid(&id)?;
    let mut tx = pool.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1::text, 0))")
        .bind(product_id)
        .execute(&mut *tx)
        .await?;
    let available: rust_decimal::Decimal = sqlx::query_scalar("SELECT COALESCE((SELECT SUM(quantity) FROM stock_movements WHERE product_id=$1),0) - COALESCE((SELECT SUM(quantity) FROM stock_reservations WHERE product_id=$1 AND status='active'),0)").bind(product_id).fetch_one(&mut *tx).await?;
    if available < input.quantity {
        return Err(ApiError::InvalidInput(
            "insufficient available stock".into(),
        ));
    }
    let row = sqlx::query_as::<_, StockReservation>("INSERT INTO stock_reservations (id, product_id, quantity, location, purpose, source_reference) VALUES ($1,$2,$3,$4,$5,$6) RETURNING *")
        .bind(Uuid::new_v4()).bind(product_id).bind(input.quantity).bind(input.location.unwrap_or_else(|| "Unassigned".into())).bind(required(input.purpose, "purpose")?).bind(input.source_reference).fetch_one(&mut *tx).await?;
    tx.commit().await?;
    Ok(Json(row))
}

async fn list_reservations(
    Path(id): Path<String>,
    State(pool): State<PgPool>,
) -> Result<Json<Vec<StockReservation>>, ApiError> {
    let rows = sqlx::query_as::<_, StockReservation>(
        "SELECT * FROM stock_reservations WHERE product_id=$1 ORDER BY created_at DESC",
    )
    .bind(parse_uuid(&id)?)
    .fetch_all(&pool)
    .await?;
    Ok(Json(rows))
}

async fn release_reservation(
    Path(reservation_id): Path<String>,
    State(pool): State<PgPool>,
) -> Result<Json<StockReservation>, ApiError> {
    let row = sqlx::query_as::<_, StockReservation>("UPDATE stock_reservations SET status='released', updated_at=NOW() WHERE id=$1 AND status='active' RETURNING *").bind(parse_uuid(&reservation_id)?).fetch_optional(&pool).await?;
    row.map(Json).ok_or(ApiError::NotFound)
}

async fn issue_stock(
    Path(id): Path<String>,
    State(pool): State<PgPool>,
    Json(input): Json<IssueInput>,
) -> Result<Json<StockMovement>, ApiError> {
    if input.quantity <= rust_decimal::Decimal::ZERO {
        return Err(ApiError::InvalidInput(
            "quantity must be greater than zero".into(),
        ));
    }
    let product_id = parse_uuid(&id)?;
    if let Some(existing) =
        sqlx::query_as::<_, StockMovement>("SELECT * FROM stock_movements WHERE idempotency_key=$1")
            .bind(&input.idempotency_key)
            .fetch_optional(&pool)
            .await?
    {
        return Ok(Json(existing));
    }
    let mut tx = pool.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1::text, 0))")
        .bind(product_id)
        .execute(&mut *tx)
        .await?;
    let available: rust_decimal::Decimal = sqlx::query_scalar("SELECT COALESCE((SELECT SUM(quantity) FROM stock_movements WHERE product_id=$1),0) - COALESCE((SELECT SUM(quantity) FROM stock_reservations WHERE product_id=$1 AND status='active'),0)").bind(product_id).fetch_one(&mut *tx).await?;
    if input.reservation_id.is_none() && available < input.quantity {
        return Err(ApiError::InvalidInput(
            "insufficient available stock".into(),
        ));
    }
    if let Some(reservation_id) = input.reservation_id {
        let reservation_quantity: rust_decimal::Decimal = sqlx::query_scalar("SELECT quantity FROM stock_reservations WHERE id=$1 AND product_id=$2 AND status='active'").bind(reservation_id).bind(product_id).fetch_optional(&mut *tx).await?.ok_or(ApiError::NotFound)?;
        if reservation_quantity < input.quantity {
            return Err(ApiError::InvalidInput(
                "issue exceeds active reservation".into(),
            ));
        }
        if reservation_quantity == input.quantity {
            sqlx::query(
                "UPDATE stock_reservations SET status='fulfilled', updated_at=NOW() WHERE id=$1",
            )
            .bind(reservation_id)
            .execute(&mut *tx)
            .await?;
        } else {
            sqlx::query(
                "UPDATE stock_reservations SET quantity=quantity-$1, updated_at=NOW() WHERE id=$2",
            )
            .bind(input.quantity)
            .bind(reservation_id)
            .execute(&mut *tx)
            .await?;
        }
    }
    let row = sqlx::query_as::<_, StockMovement>("INSERT INTO stock_movements (id, product_id, movement_type, quantity, location, source_reference, idempotency_key) VALUES ($1,$2,'issue',$3 * -1,$4,$5,$6) ON CONFLICT (idempotency_key) DO UPDATE SET id=stock_movements.id RETURNING *")
        .bind(Uuid::new_v4()).bind(product_id).bind(input.quantity).bind(input.location.unwrap_or_else(|| "Unassigned".into())).bind(input.source_reference).bind(input.idempotency_key).fetch_one(&mut *tx).await?;
    tx.commit().await?;
    Ok(Json(row))
}

async fn list_repair_assets(
    State(pool): State<PgPool>,
) -> Result<Json<Vec<RepairAsset>>, ApiError> {
    let rows =
        sqlx::query_as::<_, RepairAsset>("SELECT * FROM repair_assets ORDER BY updated_at DESC")
            .fetch_all(&pool)
            .await?;
    Ok(Json(rows))
}

async fn create_repair_asset(
    State(pool): State<PgPool>,
    Json(input): Json<RepairAssetInput>,
) -> Result<Json<RepairAsset>, ApiError> {
    validate_identifier(&input.identifier_type, input.identifier_value.as_deref())?;
    let row = sqlx::query_as::<_, RepairAsset>("INSERT INTO repair_assets (id, customer_party_id, product_id, description, brand, model, identifier_type, identifier_value, intake_condition, accessories) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10) RETURNING *")
        .bind(Uuid::new_v4()).bind(input.customer_party_id).bind(input.product_id).bind(required(input.description, "description")?).bind(input.brand).bind(input.model).bind(input.identifier_type).bind(input.identifier_value).bind(input.intake_condition).bind(input.accessories).fetch_one(&pool).await?;
    Ok(Json(row))
}

async fn list_repair_jobs(State(pool): State<PgPool>) -> Result<Json<Vec<RepairJob>>, ApiError> {
    let rows = sqlx::query_as::<_, RepairJob>("SELECT * FROM repair_jobs ORDER BY updated_at DESC")
        .fetch_all(&pool)
        .await?;
    Ok(Json(rows))
}

async fn get_repair_job(
    Path(id): Path<String>,
    State(pool): State<PgPool>,
) -> Result<Json<RepairJob>, ApiError> {
    let row = sqlx::query_as::<_, RepairJob>("SELECT * FROM repair_jobs WHERE id=$1")
        .bind(parse_uuid(&id)?)
        .fetch_optional(&pool)
        .await?;
    row.map(Json).ok_or(ApiError::NotFound)
}

async fn create_repair_job(
    State(pool): State<PgPool>,
    Json(input): Json<RepairJobInput>,
) -> Result<Json<RepairJob>, ApiError> {
    validate_job_input(&input)?;
    let mut tx = pool.begin().await?;
    let job_number: String =
        sqlx::query_scalar("SELECT 'JOB-' || LPAD(nextval('job_number_seq')::text, 6, '0')")
            .fetch_one(&mut *tx)
            .await?;
    let id = Uuid::new_v4();
    let row = sqlx::query_as::<_, RepairJob>("INSERT INTO repair_jobs (id, job_number, customer_party_id, repair_asset_id, promised_at, technician_party_id, priority, client_fault, observations, estimate, customer_approved, agreed_estimate, internal_notes, customer_notes) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14) RETURNING *")
        .bind(id).bind(&job_number).bind(input.customer_party_id).bind(input.repair_asset_id).bind(input.promised_at).bind(input.technician_party_id).bind(input.priority.unwrap_or_else(|| "normal".into())).bind(required(input.client_fault, "client_fault")?).bind(input.observations).bind(input.estimate).bind(input.customer_approved).bind(input.agreed_estimate).bind(input.internal_notes).bind(input.customer_notes).fetch_one(&mut *tx).await?;
    sqlx::query("INSERT INTO repair_job_status_history (id, job_id, status, note) VALUES ($1,$2,'draft','Job created')").bind(Uuid::new_v4()).bind(id).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(Json(row))
}

async fn update_repair_job(
    Path(id): Path<String>,
    State(pool): State<PgPool>,
    Json(input): Json<RepairJobInput>,
) -> Result<Json<RepairJob>, ApiError> {
    validate_job_input(&input)?;
    let row = sqlx::query_as::<_, RepairJob>("UPDATE repair_jobs SET customer_party_id=$2, repair_asset_id=$3, promised_at=$4, technician_party_id=$5, priority=$6, client_fault=$7, observations=$8, estimate=$9, customer_approved=$10, agreed_estimate=$11, internal_notes=$12, customer_notes=$13, updated_at=NOW(), version=version+1 WHERE id=$1 RETURNING *")
        .bind(parse_uuid(&id)?).bind(input.customer_party_id).bind(input.repair_asset_id).bind(input.promised_at).bind(input.technician_party_id).bind(input.priority.unwrap_or_else(|| "normal".into())).bind(required(input.client_fault, "client_fault")?).bind(input.observations).bind(input.estimate).bind(input.customer_approved).bind(input.agreed_estimate).bind(input.internal_notes).bind(input.customer_notes).fetch_optional(&pool).await?;
    row.map(Json).ok_or(ApiError::NotFound)
}

async fn update_job_status(
    Path(id): Path<String>,
    State(pool): State<PgPool>,
    Json(input): Json<StatusInput>,
) -> Result<Json<RepairJob>, ApiError> {
    validate_status(&input.status)?;
    let mut tx = pool.begin().await?;
    let job_id = parse_uuid(&id)?;
    let row = sqlx::query_as::<_, RepairJob>("UPDATE repair_jobs SET status=$2, updated_at=NOW(), version=version+1 WHERE id=$1 RETURNING *").bind(job_id).bind(&input.status).fetch_optional(&mut *tx).await?.ok_or(ApiError::NotFound)?;
    sqlx::query(
        "INSERT INTO repair_job_status_history (id, job_id, status, note) VALUES ($1,$2,$3,$4)",
    )
    .bind(Uuid::new_v4())
    .bind(job_id)
    .bind(&input.status)
    .bind(input.note)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(Json(row))
}

async fn list_job_history(
    Path(id): Path<String>,
    State(pool): State<PgPool>,
) -> Result<Json<Vec<RepairJobStatusHistory>>, ApiError> {
    let rows = sqlx::query_as::<_, RepairJobStatusHistory>(
        "SELECT * FROM repair_job_status_history WHERE job_id=$1 ORDER BY changed_at",
    )
    .bind(parse_uuid(&id)?)
    .fetch_all(&pool)
    .await?;
    Ok(Json(rows))
}

async fn list_refurbishment_jobs(
    State(pool): State<PgPool>,
) -> Result<Json<Vec<RefurbishmentJob>>, ApiError> {
    let rows = sqlx::query_as::<_, RefurbishmentJob>(
        "SELECT * FROM refurbishment_jobs ORDER BY updated_at DESC",
    )
    .fetch_all(&pool)
    .await?;
    Ok(Json(rows))
}

async fn create_refurbishment_job(
    State(pool): State<PgPool>,
    Json(input): Json<RefurbishmentJobInput>,
) -> Result<Json<RefurbishmentJob>, ApiError> {
    let fault = required(input.fault, "fault")?;
    let mut tx = pool.begin().await?;
    let job_number: String = sqlx::query_scalar(
        "SELECT 'REF-' || LPAD(nextval('refurbishment_job_number_seq')::text, 6, '0')",
    )
    .fetch_one(&mut *tx)
    .await?;
    let row = sqlx::query_as::<_, RefurbishmentJob>("INSERT INTO refurbishment_jobs (id,job_number,product_id,priority,fault,estimate,internal_notes) VALUES ($1,$2,$3,$4,$5,$6,$7) RETURNING *")
        .bind(Uuid::new_v4()).bind(job_number).bind(input.product_id).bind(input.priority.unwrap_or_else(|| "normal".into())).bind(fault).bind(input.estimate).bind(input.internal_notes).fetch_one(&mut *tx).await?;
    tx.commit().await?;
    Ok(Json(row))
}

async fn update_refurbishment_status(
    Path(id): Path<String>,
    State(pool): State<PgPool>,
    Json(input): Json<StatusInput>,
) -> Result<Json<RefurbishmentJob>, ApiError> {
    if ![
        "draft",
        "diagnosing",
        "repairing",
        "testing",
        "ready_for_sale",
        "completed",
        "cancelled",
    ]
    .contains(&input.status.as_str())
    {
        return Err(ApiError::InvalidInput(
            "invalid refurbishment status".into(),
        ));
    }
    let row = sqlx::query_as::<_, RefurbishmentJob>("UPDATE refurbishment_jobs SET status=$2,updated_at=NOW(),version=version+1 WHERE id=$1 RETURNING *")
        .bind(parse_uuid(&id)?).bind(input.status).fetch_optional(&pool).await?;
    row.map(Json).ok_or(ApiError::NotFound)
}

async fn list_purchase_orders(
    State(pool): State<PgPool>,
) -> Result<Json<Vec<PurchaseOrder>>, ApiError> {
    let rows = sqlx::query_as::<_, PurchaseOrder>(
        "SELECT * FROM purchase_orders ORDER BY order_date DESC, order_number DESC",
    )
    .fetch_all(&pool)
    .await?;
    Ok(Json(rows))
}

async fn get_purchase_order(
    Path(id): Path<String>,
    State(pool): State<PgPool>,
) -> Result<Json<PurchaseOrderDetail>, ApiError> {
    let order_id = parse_uuid(&id)?;
    let order = sqlx::query_as::<_, PurchaseOrder>("SELECT * FROM purchase_orders WHERE id=$1")
        .bind(order_id)
        .fetch_optional(&pool)
        .await?
        .ok_or(ApiError::NotFound)?;
    let lines = sqlx::query_as::<_, PurchaseOrderLine>(
        "SELECT * FROM purchase_order_lines WHERE purchase_order_id=$1 ORDER BY created_at",
    )
    .bind(order_id)
    .fetch_all(&pool)
    .await?;
    Ok(Json(PurchaseOrderDetail { order, lines }))
}

async fn create_purchase_order(
    State(pool): State<PgPool>,
    Json(input): Json<PurchaseOrderInput>,
) -> Result<Json<PurchaseOrderDetail>, ApiError> {
    if input.lines.is_empty() {
        return Err(ApiError::InvalidInput(
            "at least one purchase line is required".into(),
        ));
    }
    for line in &input.lines {
        if line.quantity <= rust_decimal::Decimal::ZERO {
            return Err(ApiError::InvalidInput(
                "line quantity must be greater than zero".into(),
            ));
        }
        if line.unit_cost < rust_decimal::Decimal::ZERO {
            return Err(ApiError::InvalidInput(
                "unit cost cannot be negative".into(),
            ));
        }
        if line.tax_rate.unwrap_or_default() < rust_decimal::Decimal::ZERO {
            return Err(ApiError::InvalidInput("tax rate cannot be negative".into()));
        }
    }
    let mut tx = pool.begin().await?;
    let id = Uuid::new_v4();
    let order_number: String = sqlx::query_scalar(
        "SELECT 'PO-' || LPAD(nextval('purchase_order_number_seq')::text, 6, '0')",
    )
    .fetch_one(&mut *tx)
    .await?;
    let order = sqlx::query_as::<_, PurchaseOrder>("INSERT INTO purchase_orders (id, order_number, supplier_party_id, currency, notes) VALUES ($1,$2,$3,$4,$5) RETURNING *")
        .bind(id)
        .bind(order_number)
        .bind(input.supplier_party_id)
        .bind(input.currency.unwrap_or_else(|| "AUD".into()).to_uppercase())
        .bind(input.notes)
        .fetch_one(&mut *tx)
        .await?;
    for line in input.lines {
        sqlx::query("INSERT INTO purchase_order_lines (id, purchase_order_id, product_id, description, supplier_item_number, quantity, unit_cost, tax_rate) VALUES ($1,$2,$3,$4,$5,$6,$7,$8)")
            .bind(Uuid::new_v4())
            .bind(id)
            .bind(line.product_id)
            .bind(required(line.description, "line description")?)
            .bind(line.supplier_item_number)
            .bind(line.quantity)
            .bind(line.unit_cost)
            .bind(line.tax_rate.unwrap_or_default())
            .execute(&mut *tx)
            .await?;
    }
    let lines = sqlx::query_as::<_, PurchaseOrderLine>(
        "SELECT * FROM purchase_order_lines WHERE purchase_order_id=$1 ORDER BY created_at",
    )
    .bind(id)
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(Json(PurchaseOrderDetail { order, lines }))
}

async fn receive_purchase_order(
    Path(id): Path<String>,
    State(pool): State<PgPool>,
    Json(input): Json<PurchaseReceiptInput>,
) -> Result<Json<PurchaseOrderDetail>, ApiError> {
    if input.quantity <= rust_decimal::Decimal::ZERO {
        return Err(ApiError::InvalidInput(
            "received quantity must be greater than zero".into(),
        ));
    }
    let order_id = parse_uuid(&id)?;
    if let Some(source_reference) = sqlx::query_scalar::<_, Option<String>>(
        "SELECT source_reference FROM stock_movements WHERE idempotency_key=$1",
    )
    .bind(&input.idempotency_key)
    .fetch_optional(&pool)
    .await?
    {
        let order_number = source_reference.ok_or_else(|| {
            ApiError::InvalidInput(
                "idempotency key already belongs to another stock receipt".into(),
            )
        })?;
        let existing_order_id: Uuid =
            sqlx::query_scalar("SELECT id FROM purchase_orders WHERE order_number=$1")
                .bind(order_number)
                .fetch_one(&pool)
                .await?;
        return get_purchase_order(Path(existing_order_id.to_string()), State(pool)).await;
    }
    let mut tx = pool.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1::text, 0))")
        .bind(input.line_id)
        .execute(&mut *tx)
        .await?;
    let order =
        sqlx::query_as::<_, PurchaseOrder>("SELECT * FROM purchase_orders WHERE id=$1 FOR UPDATE")
            .bind(order_id)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or(ApiError::NotFound)?;
    if order.status == "cancelled" {
        return Err(ApiError::InvalidInput(
            "cancelled purchase orders cannot be received".into(),
        ));
    }
    let line = sqlx::query_as::<_, PurchaseOrderLine>(
        "SELECT * FROM purchase_order_lines WHERE id=$1 AND purchase_order_id=$2 FOR UPDATE",
    )
    .bind(input.line_id)
    .bind(order_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(ApiError::NotFound)?;
    let remaining = line.quantity - line.received_quantity;
    if input.quantity > remaining {
        return Err(ApiError::InvalidInput(
            "received quantity exceeds the remaining ordered quantity".into(),
        ));
    }
    sqlx::query("INSERT INTO stock_movements (id, product_id, movement_type, quantity, location, unit_cost, source_reference, idempotency_key) VALUES ($1,$2,'receipt',$3,$4,$5,$6,$7)")
        .bind(Uuid::new_v4())
        .bind(line.product_id)
        .bind(input.quantity)
        .bind(input.location.unwrap_or_else(|| "Unassigned".into()))
        .bind(input.unit_cost.unwrap_or(line.unit_cost))
        .bind(&order.order_number)
        .bind(&input.idempotency_key)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "UPDATE purchase_order_lines SET received_quantity=received_quantity+$2 WHERE id=$1",
    )
    .bind(input.line_id)
    .bind(input.quantity)
    .execute(&mut *tx)
    .await?;
    let has_unreceived: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM purchase_order_lines WHERE purchase_order_id=$1 AND received_quantity < quantity)",
    )
    .bind(order_id)
    .fetch_one(&mut *tx)
    .await?;
    let has_received: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM purchase_order_lines WHERE purchase_order_id=$1 AND received_quantity > 0)",
    )
    .bind(order_id)
    .fetch_one(&mut *tx)
    .await?;
    let status = if has_unreceived {
        if has_received {
            "partially_received"
        } else {
            order.status.as_str()
        }
    } else {
        "received"
    };
    sqlx::query(
        "UPDATE purchase_orders SET status=$2,updated_at=NOW(),version=version+1 WHERE id=$1",
    )
    .bind(order_id)
    .bind(status)
    .execute(&mut *tx)
    .await?;
    let order = sqlx::query_as::<_, PurchaseOrder>("SELECT * FROM purchase_orders WHERE id=$1")
        .bind(order_id)
        .fetch_one(&mut *tx)
        .await?;
    let lines = sqlx::query_as::<_, PurchaseOrderLine>(
        "SELECT * FROM purchase_order_lines WHERE purchase_order_id=$1 ORDER BY created_at",
    )
    .bind(order_id)
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(Json(PurchaseOrderDetail { order, lines }))
}

fn validate_identifier(kind: &str, value: Option<&str>) -> Result<(), ApiError> {
    if !["manufacturer_serial", "custom_id", "na"].contains(&kind) {
        return Err(ApiError::InvalidInput(
            "identifier_type must be manufacturer_serial, custom_id or na".into(),
        ));
    }
    if kind == "na" && value.is_some() {
        return Err(ApiError::InvalidInput(
            "N/A assets must not have an identifier value".into(),
        ));
    }
    if kind != "na" && value.map(str::trim).filter(|v| !v.is_empty()).is_none() {
        return Err(ApiError::InvalidInput(
            "an identifier value is required".into(),
        ));
    }
    Ok(())
}

fn validate_status(status: &str) -> Result<(), ApiError> {
    [
        "draft",
        "booked",
        "received",
        "diagnosing",
        "awaiting_approval",
        "awaiting_parts",
        "repairing",
        "testing",
        "ready_for_collection",
        "completed",
        "collected",
        "cancelled",
    ]
    .contains(&status)
    .then_some(())
    .ok_or_else(|| ApiError::InvalidInput("invalid job status".into()))
}

fn validate_job_input(input: &RepairJobInput) -> Result<(), ApiError> {
    let priority = input.priority.as_deref().unwrap_or("normal");
    ["low", "normal", "high", "urgent"]
        .contains(&priority)
        .then_some(())
        .ok_or_else(|| ApiError::InvalidInput("invalid job priority".into()))?;
    if input
        .estimate
        .is_some_and(|v| v < rust_decimal::Decimal::ZERO)
        || input
            .agreed_estimate
            .is_some_and(|v| v < rust_decimal::Decimal::ZERO)
    {
        return Err(ApiError::InvalidInput(
            "estimates cannot be negative".into(),
        ));
    }
    Ok(())
}

fn required(value: String, field: &str) -> Result<String, ApiError> {
    let value = value.trim().to_string();
    (!value.is_empty())
        .then_some(value)
        .ok_or_else(|| ApiError::InvalidInput(format!("{field} is required")))
}

fn validate_image_data(data_url: &str) -> Result<(), ApiError> {
    if data_url.len() > 8 * 1024 * 1024 {
        return Err(ApiError::InvalidInput(
            "image must be 8 MB or smaller".into(),
        ));
    }
    if !(data_url.starts_with("data:image/jpeg;base64,")
        || data_url.starts_with("data:image/png;base64,")
        || data_url.starts_with("data:image/webp;base64,"))
    {
        return Err(ApiError::InvalidInput(
            "only JPEG, PNG or WebP images are supported".into(),
        ));
    }
    Ok(())
}

async fn save_party(
    pool: &PgPool,
    id: Uuid,
    input: PartyInput,
    updating: bool,
) -> Result<Party, ApiError> {
    let display_name = required(input.display_name, "display_name")?;
    let mut tx = pool.begin().await?;
    let row = if updating {
        sqlx::query_as::<_, Party>("UPDATE parties SET display_name=$2, legal_name=$3, trading_name=$4, email=$5, phone=$6, abn=$7, currency=$8, tax_code=$9, notes=$10, updated_at=NOW(), version=version+1 WHERE id=$1 AND archived_at IS NULL RETURNING *")
            .bind(id).bind(display_name).bind(input.legal_name).bind(input.trading_name).bind(input.email).bind(input.phone).bind(input.abn).bind(input.currency.unwrap_or_else(|| "AUD".into()).to_uppercase()).bind(input.tax_code).bind(input.notes).fetch_optional(&mut *tx).await?
            .ok_or(ApiError::NotFound)?
    } else {
        sqlx::query_as::<_, Party>("INSERT INTO parties (id, display_name, legal_name, trading_name, email, phone, abn, currency, tax_code, notes) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10) RETURNING *")
            .bind(id).bind(display_name).bind(input.legal_name).bind(input.trading_name).bind(input.email).bind(input.phone).bind(input.abn).bind(input.currency.unwrap_or_else(|| "AUD".into()).to_uppercase()).bind(input.tax_code).bind(input.notes).fetch_one(&mut *tx).await?
    };
    sqlx::query("DELETE FROM party_roles WHERE party_id=$1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    for role in input.roles {
        let role = role.to_lowercase();
        if !["customer", "supplier"].contains(&role.as_str()) {
            return Err(ApiError::InvalidInput(
                "roles must contain customer and/or supplier".into(),
            ));
        }
        sqlx::query("INSERT INTO party_roles (party_id, role) VALUES ($1,$2)")
            .bind(id)
            .bind(role)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(row)
}

async fn archive(pool: &PgPool, table: &str, id: &Uuid) -> Result<(), ApiError> {
    let query = format!("UPDATE {table} SET archived_at=NOW(), active=false, updated_at=NOW(), version=version+1 WHERE id=$1 AND archived_at IS NULL");
    let result = sqlx::query(&query).bind(id).execute(pool).await?;
    (result.rows_affected() == 1)
        .then_some(())
        .ok_or(ApiError::NotFound)
}
