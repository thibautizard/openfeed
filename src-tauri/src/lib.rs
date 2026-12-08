use serde::Serialize;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePool, SqlitePoolOptions};
use tauri::{Manager, State};
use tauri_specta::{Builder, collect_commands};

// 1. Struct partagée : lue depuis SQL (FromRow), envoyée au front (Serialize), typée en TS (specta::Type)
#[derive(Serialize, specta::Type, sqlx::FromRow)]
pub struct Folder {
    // i64 refusé par défaut par specta-typescript : exporté en `number` (ids SQLite < 2^53).
    #[specta(type = specta_typescript::Number)]
    id: i64,
    name: String,
    #[specta(type = specta_typescript::Number)]
    position: i64,
}

// 2. Commande : Tauri injecte le pool via State
#[tauri::command]
#[specta::specta]
async fn list_folders(pool: State<'_, SqlitePool>) -> Result<Vec<Folder>, String> {
    sqlx::query_as::<_, Folder>("SELECT id, name, position FROM folders ORDER BY position")
        .fetch_all(pool.inner())
        .await
        .map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // 3. Registre des commandes + export TS en dev
    let builder = Builder::<tauri::Wry>::new().commands(collect_commands![list_folders]);
    #[cfg(debug_assertions)]
    builder
        .export(
            specta_typescript::Typescript::default(),
            "../src/bindings.ts",
        )
        .expect("export bindings");

    tauri::Builder::default()
        .invoke_handler(builder.invoke_handler())
        .setup(move |app| {
            builder.mount_events(app);
            // 4. Base dans le dossier de données de l'OS
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let opts = SqliteConnectOptions::new()
                .filename(dir.join("openfeed.db"))
                .create_if_missing(true)
                .journal_mode(SqliteJournalMode::Wal)
                .foreign_keys(true);
            // 5. setup est synchrone : on attend la connexion + migrations
            let pool = tauri::async_runtime::block_on(async {
                let pool = SqlitePoolOptions::new().connect_with(opts).await?;
                sqlx::migrate!("./migrations").run(&pool).await?;
                Ok::<_, Box<dyn std::error::Error>>(pool)
            })?;
            app.manage(pool); // 6. Dispo dans toutes les commandes
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
