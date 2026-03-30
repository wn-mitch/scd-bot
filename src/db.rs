use sqlx::SqlitePool;

#[derive(Debug, Clone)]
pub struct Event {
    pub id: i64,
    pub name: String,
    pub bcp_event_id: Option<String>,
    pub date: String,
    pub category: Option<String>,
    pub subcategory: Option<String>,
}

// -- Teammates --

pub async fn add_teammate(pool: &SqlitePool, name: &str) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO teammates (name) VALUES (?)")
        .bind(name)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn remove_teammate(pool: &SqlitePool, name: &str) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM teammates WHERE name = ? COLLATE NOCASE")
        .bind(name)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn list_teammates(pool: &SqlitePool) -> Result<Vec<String>, sqlx::Error> {
    let rows = sqlx::query_as::<_, (String,)>(
        "SELECT name FROM teammates ORDER BY name COLLATE NOCASE ASC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|(name,)| name).collect())
}

// -- Events --

pub async fn add_event(
    pool: &SqlitePool,
    name: &str,
    bcp_event_id: Option<&str>,
    date: &str,
    category: Option<&str>,
    subcategory: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO events (name, bcp_event_id, date, category, subcategory) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(name)
    .bind(bcp_event_id)
    .bind(date)
    .bind(category)
    .bind(subcategory)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list_events(
    pool: &SqlitePool,
    category: Option<&str>,
    subcategory: Option<&str>,
) -> Result<Vec<Event>, sqlx::Error> {
    let rows = if let Some(cat) = category {
        if let Some(sub) = subcategory {
            sqlx::query_as::<_, (i64, String, Option<String>, String, Option<String>, Option<String>)>(
                "SELECT id, name, bcp_event_id, date, category, subcategory FROM events WHERE category = ? COLLATE NOCASE AND subcategory = ? COLLATE NOCASE ORDER BY date DESC",
            )
            .bind(cat)
            .bind(sub)
            .fetch_all(pool)
            .await?
        } else {
            sqlx::query_as::<_, (i64, String, Option<String>, String, Option<String>, Option<String>)>(
                "SELECT id, name, bcp_event_id, date, category, subcategory FROM events WHERE category = ? COLLATE NOCASE ORDER BY date DESC",
            )
            .bind(cat)
            .fetch_all(pool)
            .await?
        }
    } else if let Some(sub) = subcategory {
        sqlx::query_as::<_, (i64, String, Option<String>, String, Option<String>, Option<String>)>(
            "SELECT id, name, bcp_event_id, date, category, subcategory FROM events WHERE subcategory = ? COLLATE NOCASE ORDER BY date DESC",
        )
        .bind(sub)
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as::<_, (i64, String, Option<String>, String, Option<String>, Option<String>)>(
            "SELECT id, name, bcp_event_id, date, category, subcategory FROM events ORDER BY date DESC",
        )
        .fetch_all(pool)
        .await?
    };

    Ok(rows
        .into_iter()
        .map(|(id, name, bcp_event_id, date, category, subcategory)| Event {
            id,
            name,
            bcp_event_id,
            date,
            category,
            subcategory,
        })
        .collect())
}

pub async fn resolve_event(
    pool: &SqlitePool,
    number: i64,
) -> Result<Option<Event>, sqlx::Error> {
    let offset = number - 1;
    let row = sqlx::query_as::<_, (i64, String, Option<String>, String, Option<String>, Option<String>)>(
        "SELECT id, name, bcp_event_id, date, category, subcategory FROM events ORDER BY date DESC LIMIT 1 OFFSET ?",
    )
    .bind(offset)
    .fetch_optional(pool)
    .await?;

    Ok(row.map(|(id, name, bcp_event_id, date, category, subcategory)| Event {
        id,
        name,
        bcp_event_id,
        date,
        category,
        subcategory,
    }))
}

pub async fn remove_event(pool: &SqlitePool, number: i64) -> Result<bool, sqlx::Error> {
    let event = resolve_event(pool, number).await?;
    match event {
        Some(e) => {
            sqlx::query("DELETE FROM events WHERE id = ?")
                .bind(e.id)
                .execute(pool)
                .await?;
            Ok(true)
        }
        None => Ok(false),
    }
}

// -- Config --

pub async fn get_config(pool: &SqlitePool, key: &str) -> Result<Option<String>, sqlx::Error> {
    let row =
        sqlx::query_as::<_, (String,)>("SELECT value FROM config WHERE key = ?")
            .bind(key)
            .fetch_optional(pool)
            .await?;
    Ok(row.map(|(v,)| v))
}

pub async fn set_config(
    pool: &SqlitePool,
    key: &str,
    value: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO config (key, value) VALUES (?, ?) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
    )
    .bind(key)
    .bind(value)
    .execute(pool)
    .await?;
    Ok(())
}
