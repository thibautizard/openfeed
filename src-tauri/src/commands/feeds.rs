use serde::Serialize;
use sqlx::SqlitePool;
use tauri::State;

#[derive(Serialize, specta::Type, sqlx::FromRow)]
pub struct Feed {
    #[specta(type = specta_typescript::Number)]
    id: i64,
    title: String,
    url: String,
    site_url: Option<String>,
}

#[tauri::command]
#[specta::specta]
pub async fn add_feed(pool: State<'_, SqlitePool>, url: String) -> Result<Feed, String> {
    let err = |e: &dyn std::fmt::Display| e.to_string();

    // Fetch + parse
    let bytes = reqwest::get(&url)
        .await
        .map_err(|e| err(&e))?
        .error_for_status()
        .map_err(|e| err(&e))?
        .bytes()
        .await
        .map_err(|e| err(&e))?;
    let parsed = feed_rs::parser::parse(&bytes[..]).map_err(|e| err(&e))?;

    let title = parsed
        .title
        .map(|t| t.content)
        .unwrap_or_else(|| url.clone());
    let site_url = parsed.links.first().map(|l| l.href.clone());

    // Transaction : tout ou rien
    let mut tx = pool.begin().await.map_err(|e| err(&e))?;
    let feed = sqlx::query_as::<_, Feed>(
        "INSERT INTO feeds (url, title, site_url) VALUES (?, ?, ?)
         RETURNING id, title, url, site_url",
    )
    .bind(&url)
    .bind(&title)
    .bind(&site_url)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| err(&e))?;

    for entry in parsed.entries {
        sqlx::query(
            "INSERT INTO articles (feed_id, guid, url, title, author, summary, content_html, published_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)
             ON CONFLICT (feed_id, guid) DO NOTHING")
            .bind(feed.id)
            .bind(&entry.id)
            .bind(entry.links.first().map(|l| l.href.clone()))
            .bind(entry.title.map(|t| t.content).unwrap_or_default())
            .bind(entry.authors.first().map(|a| a.name.clone()))
            .bind(entry.summary.map(|s| s.content))
            .bind(entry.content.and_then(|c| c.body))
            .bind(entry.published.or(entry.updated).map(|d| d.timestamp().to_string()))
            .execute(&mut *tx).await.map_err(|e| err(&e))?;
    }
    tx.commit().await.map_err(|e| err(&e))?;
    Ok(feed)
}
