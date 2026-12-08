use serde::Serialize;
use sqlx::SqlitePool;
use tauri::State;

#[derive(Serialize, specta::Type, sqlx::FromRow)]
pub struct Folder {
    #[specta(type = specta_typescript::Number)]
    id: i64,
    name: String,
    #[specta(type = specta_typescript::Number)]
    position: i64,
}

#[tauri::command]
#[specta::specta]
pub async fn list_folders(pool: State<'_, SqlitePool>) -> Result<Vec<Folder>, String> {
    sqlx::query_as::<_, Folder>("SELECT id, name, position FROM folders ORDER BY position")
        .fetch_all(pool.inner())
        .await
        .map_err(|e| e.to_string())
}
