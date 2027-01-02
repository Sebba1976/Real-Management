#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod local;

use tauri::Manager;

/// Creates the native shell around the shared frontend. Business rules remain in the Rust API/domain layers.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            // Keep the workspace outside the installer-managed local cache so replacing or uninstalling a package does not remove business records.
            let dir = app.path().app_data_dir()?;
            let legacy_dir = app.path().app_local_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let database_path = dir.join("real-management.sqlite");
            let legacy_path = legacy_dir.join("real-management.sqlite");
            if !database_path.exists() && legacy_path.exists() {
                std::fs::copy(&legacy_path, &database_path)?;
                for suffix in ["-wal", "-shm"] {
                    let legacy_sidecar = legacy_dir.join(format!("real-management.sqlite{suffix}"));
                    if legacy_sidecar.exists() {
                        std::fs::copy(&legacy_sidecar, dir.join(format!("real-management.sqlite{suffix}")))?;
                    }
                }
            }
            let db = tauri::async_runtime::block_on(local::create_pool(
                database_path,
            ))?;
            app.manage(db);
            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            local::local_list_products,
            local::local_create_product,
            local::local_update_product,
            local::local_archive_product,
            local::local_list_parties,
            local::local_create_party,
            local::local_update_party,
            local::local_archive_party,
            local::local_stock_summary,
            local::local_list_stock_movements,
            local::local_receive_stock,
            local::local_list_reservations,
            local::local_reserve_stock,
            local::local_release_reservation,
            local::local_issue_stock,
            local::local_list_jobs,
            local::local_create_repair_asset,
            local::local_create_repair_job,
            local::local_update_job_status,
            local::local_get_business_settings,
            local::local_save_business_settings,
            local::local_list_product_photos,
            local::local_add_product_photo,
            local::local_list_refurbishment_jobs,
            local::local_create_refurbishment_job,
            local::local_update_refurbishment_status,
            local::local_list_purchase_orders,
            local::local_get_purchase_order,
            local::local_create_purchase_order,
            local::local_receive_purchase_order
        ])
        .run(tauri::generate_context!())
        .expect("error while running Real Management");
}
