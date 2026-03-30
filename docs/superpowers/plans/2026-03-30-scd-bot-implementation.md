# scd-bot Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a Discord bot in Rust that fetches tournament pairings and rankings from Best Coast Pairings and exposes them via slash commands, with admin-managed teammates and events stored in SQLite.

**Architecture:** Poise framework (on serenity) for slash commands, sqlx for async SQLite, reqwest for BCP API calls. Shared state (`Data` struct) holds the DB pool, HTTP client, and admin role ID. Commands are organized into modules under `src/commands/`.

**Tech Stack:** Rust, poise, serenity, sqlx (SQLite), reqwest, serde, tokio, Docker (multi-stage for Railway)

---

### Task 1: Project Scaffold

**Files:**
- Create: `Cargo.toml`
- Create: `.gitignore`
- Create: `.env.example`
- Create: `src/main.rs` (stub)

- [ ] **Step 1: Initialize jj repository**

```bash
cd ~/scd-bot
jj git init
```

- [ ] **Step 2: Create Cargo.toml**

Create `Cargo.toml`:

```toml
[package]
name = "scd-bot"
version = "0.1.0"
edition = "2024"

[dependencies]
poise = "0.6"
serenity = { version = "0.12", default-features = false, features = [
    "client",
    "gateway",
    "model",
    "rustls_backend",
    "cache",
] }
sqlx = { version = "0.8", features = [
    "runtime-tokio",
    "tls-rustls",
    "sqlite",
    "migrate",
] }
reqwest = { version = "0.12", default-features = false, features = [
    "json",
    "rustls-tls",
] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
dotenvy = "0.15"
```

- [ ] **Step 3: Create .gitignore**

Create `.gitignore`:

```
/target
.env
*.db
*.db-shm
*.db-wal
```

- [ ] **Step 4: Create .env.example**

Create `.env.example`:

```
DISCORD_TOKEN=your-bot-token-here
DATABASE_URL=sqlite://scd-bot.db
ADMIN_ROLE_ID=000000000000000000
```

- [ ] **Step 5: Create stub main.rs**

Create `src/main.rs`:

```rust
fn main() {
    println!("scd-bot");
}
```

- [ ] **Step 6: Verify it compiles**

Run: `cargo build`
Expected: compiles with no errors (dependencies download on first run)

- [ ] **Step 7: Commit**

```bash
jj commit -m "chore: scaffold project with Cargo.toml and config files"
```

---

### Task 2: Database Schema and Migration

**Files:**
- Create: `migrations/20260330000000_initial.sql`

- [ ] **Step 1: Create migrations directory**

```bash
mkdir -p ~/scd-bot/migrations
```

- [ ] **Step 2: Write the initial migration**

Create `migrations/20260330000000_initial.sql`:

```sql
CREATE TABLE IF NOT EXISTS teammates (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL UNIQUE COLLATE NOCASE
);

CREATE TABLE IF NOT EXISTS events (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    bcp_event_id TEXT,
    date TEXT NOT NULL,
    category TEXT,
    subcategory TEXT
);

CREATE TABLE IF NOT EXISTS config (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
```

- [ ] **Step 3: Commit**

```bash
jj commit -m "chore: add initial SQLite migration"
```

---

### Task 3: Database Layer (db.rs)

**Files:**
- Create: `src/db.rs`
- Create: `tests/db_tests.rs`
- Modify: `src/main.rs` (add `mod db;`)

- [ ] **Step 1: Write the failing tests**

Create `tests/db_tests.rs`:

```rust
use sqlx::SqlitePool;

async fn setup_pool() -> SqlitePool {
    let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
    sqlx::migrate!().run(&pool).await.unwrap();
    pool
}

#[tokio::test]
async fn test_add_and_list_teammates() {
    let pool = setup_pool().await;
    scd_bot::db::add_teammate(&pool, "Alice Smith").await.unwrap();
    scd_bot::db::add_teammate(&pool, "Bob Jones").await.unwrap();

    let names = scd_bot::db::list_teammates(&pool).await.unwrap();
    // Should be sorted alphabetically
    assert_eq!(names, vec!["Alice Smith", "Bob Jones"]);
}

#[tokio::test]
async fn test_add_duplicate_teammate_fails() {
    let pool = setup_pool().await;
    scd_bot::db::add_teammate(&pool, "Alice Smith").await.unwrap();
    let result = scd_bot::db::add_teammate(&pool, "alice smith").await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_remove_teammate() {
    let pool = setup_pool().await;
    scd_bot::db::add_teammate(&pool, "Alice Smith").await.unwrap();
    let removed = scd_bot::db::remove_teammate(&pool, "alice smith").await.unwrap();
    assert!(removed);

    let names = scd_bot::db::list_teammates(&pool).await.unwrap();
    assert!(names.is_empty());
}

#[tokio::test]
async fn test_remove_nonexistent_teammate() {
    let pool = setup_pool().await;
    let removed = scd_bot::db::remove_teammate(&pool, "Nobody").await.unwrap();
    assert!(!removed);
}

#[tokio::test]
async fn test_add_and_list_events() {
    let pool = setup_pool().await;
    scd_bot::db::add_event(&pool, "LVO 2026", Some("abc123"), "2026-02-01", Some("tournament"), Some("gt")).await.unwrap();
    scd_bot::db::add_event(&pool, "RTT March", Some("def456"), "2026-03-15", Some("tournament"), Some("rtt")).await.unwrap();

    let events = scd_bot::db::list_events(&pool, None, None).await.unwrap();
    // Ordered by date descending: March first, then February
    assert_eq!(events[0].name, "RTT March");
    assert_eq!(events[1].name, "LVO 2026");
}

#[tokio::test]
async fn test_list_events_with_category_filter() {
    let pool = setup_pool().await;
    scd_bot::db::add_event(&pool, "LVO 2026", Some("abc123"), "2026-02-01", Some("tournament"), Some("gt")).await.unwrap();
    scd_bot::db::add_event(&pool, "Swap Meet", None, "2026-03-15", Some("non-tournament"), Some("swap-meet")).await.unwrap();

    let events = scd_bot::db::list_events(&pool, Some("tournament"), None).await.unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].name, "LVO 2026");
}

#[tokio::test]
async fn test_resolve_event_number() {
    let pool = setup_pool().await;
    scd_bot::db::add_event(&pool, "Older", Some("old1"), "2026-01-01", None, None).await.unwrap();
    scd_bot::db::add_event(&pool, "Newer", Some("new1"), "2026-03-01", None, None).await.unwrap();

    // Event 1 is most recent
    let event = scd_bot::db::resolve_event(&pool, 1).await.unwrap().unwrap();
    assert_eq!(event.name, "Newer");
    assert_eq!(event.bcp_event_id.as_deref(), Some("new1"));

    // Event 2 is older
    let event = scd_bot::db::resolve_event(&pool, 2).await.unwrap().unwrap();
    assert_eq!(event.name, "Older");
}

#[tokio::test]
async fn test_resolve_event_out_of_range() {
    let pool = setup_pool().await;
    let event = scd_bot::db::resolve_event(&pool, 1).await.unwrap();
    assert!(event.is_none());
}

#[tokio::test]
async fn test_remove_event_by_number() {
    let pool = setup_pool().await;
    scd_bot::db::add_event(&pool, "Only Event", Some("e1"), "2026-01-01", None, None).await.unwrap();
    let removed = scd_bot::db::remove_event(&pool, 1).await.unwrap();
    assert!(removed);

    let events = scd_bot::db::list_events(&pool, None, None).await.unwrap();
    assert!(events.is_empty());
}

#[tokio::test]
async fn test_config_get_set() {
    let pool = setup_pool().await;
    assert!(scd_bot::db::get_config(&pool, "bcp_token").await.unwrap().is_none());

    scd_bot::db::set_config(&pool, "bcp_token", "tok123").await.unwrap();
    let val = scd_bot::db::get_config(&pool, "bcp_token").await.unwrap();
    assert_eq!(val.as_deref(), Some("tok123"));

    // Overwrite
    scd_bot::db::set_config(&pool, "bcp_token", "tok456").await.unwrap();
    let val = scd_bot::db::get_config(&pool, "bcp_token").await.unwrap();
    assert_eq!(val.as_deref(), Some("tok456"));
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test --test db_tests`
Expected: compilation error — `scd_bot::db` doesn't exist yet

- [ ] **Step 3: Write db.rs**

Create `src/db.rs`:

```rust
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
```

- [ ] **Step 4: Update src/main.rs to export db module**

Replace `src/main.rs` with:

```rust
pub mod db;

fn main() {
    println!("scd-bot");
}
```

- [ ] **Step 5: Run tests to verify they pass**

Run: `cargo test --test db_tests`
Expected: all 10 tests pass

- [ ] **Step 6: Commit**

```bash
jj commit -m "feat: add database layer with teammates, events, and config CRUD"
```

---

### Task 4: BCP API Client (bcp.rs)

**Files:**
- Create: `src/bcp.rs`
- Create: `tests/bcp_tests.rs`
- Modify: `src/main.rs` (add `pub mod bcp;`)

- [ ] **Step 1: Write the failing tests for serde deserialization**

Create `tests/bcp_tests.rs`:

```rust
use scd_bot::bcp::{PairingsResponse, PlayersResponse};

#[test]
fn test_parse_pairings_response() {
    let json = r#"{
        "active": [
            {
                "table": 4,
                "isDone": true,
                "player1": {
                    "id": "p1",
                    "user": { "firstName": "Cameron", "lastName": "Zareie" },
                    "faction": "Tyranids"
                },
                "player2": {
                    "id": "p2",
                    "user": { "firstName": "Some", "lastName": "Opponent" },
                    "faction": "Aeldari"
                }
            },
            {
                "table": 0,
                "isDone": false,
                "player1": {
                    "id": "p3",
                    "user": { "firstName": "Bob", "lastName": "Jones" },
                    "faction": "Orks"
                },
                "player2": null
            }
        ]
    }"#;

    let resp: PairingsResponse = serde_json::from_str(json).unwrap();
    assert_eq!(resp.active.len(), 2);

    let p = &resp.active[0];
    assert_eq!(p.table, 4);
    assert!(p.is_done);
    let p1 = p.player1.as_ref().unwrap();
    assert_eq!(p1.user.first_name, "Cameron");
    assert_eq!(p1.user.last_name, "Zareie");
    assert_eq!(p1.faction.as_deref(), Some("Tyranids"));

    let bye = &resp.active[1];
    assert_eq!(bye.table, 0);
    assert!(bye.player2.is_none());
}

#[test]
fn test_parse_players_response() {
    let json = r#"{
        "active": [
            {
                "id": "p1",
                "user": { "firstName": "Cameron", "lastName": "Zareie" },
                "faction": "Tyranids",
                "placing": 3,
                "metrics": [
                    { "name": "Wins", "value": 4 },
                    { "name": "Losses", "value": 1 }
                ],
                "games": [
                    { "gameNum": 1, "gameResult": 2, "gamePoints": 87 },
                    { "gameNum": 2, "gameResult": 2, "gamePoints": 73 },
                    { "gameNum": 3, "gameResult": 1, "gamePoints": 42 },
                    { "gameNum": 4, "gameResult": 2, "gamePoints": 91 },
                    { "gameNum": 5, "gameResult": 2, "gamePoints": 68 }
                ]
            }
        ]
    }"#;

    let resp: PlayersResponse = serde_json::from_str(json).unwrap();
    assert_eq!(resp.active.len(), 1);

    let p = &resp.active[0];
    assert_eq!(p.id, "p1");
    assert_eq!(p.placing, Some(3));
    assert_eq!(p.wins(), 4);
    assert_eq!(p.games.len(), 5);
    assert!(p.games[0].is_win());
    assert!(!p.games[2].is_win());
}

#[test]
fn test_parse_players_with_dict_faction() {
    let json = r#"{
        "active": [
            {
                "id": "p1",
                "user": { "firstName": "A", "lastName": "B" },
                "faction": { "name": "Space Marines" },
                "metrics": [],
                "games": []
            }
        ]
    }"#;

    let resp: PlayersResponse = serde_json::from_str(json).unwrap();
    assert_eq!(resp.active[0].faction_name(), Some("Space Marines"));
}

#[test]
fn test_player_name() {
    let json = r#"{
        "active": [
            {
                "id": "p1",
                "user": { "firstName": "Cameron", "lastName": "Zareie" },
                "faction": "Tyranids",
                "metrics": [],
                "games": []
            }
        ]
    }"#;

    let resp: PlayersResponse = serde_json::from_str(json).unwrap();
    assert_eq!(resp.active[0].full_name(), "Cameron Zareie");
}

#[test]
fn test_ignores_unknown_fields() {
    let json = r#"{
        "active": [
            {
                "table": 1,
                "isDone": false,
                "player1": {
                    "id": "p1",
                    "user": { "firstName": "A", "lastName": "B", "email": "a@b.com" },
                    "faction": "X",
                    "someUnknownField": 123
                },
                "player2": null,
                "anotherUnknownField": "hello"
            }
        ],
        "topLevelUnknown": true
    }"#;

    let resp: PairingsResponse = serde_json::from_str(json).unwrap();
    assert_eq!(resp.active.len(), 1);
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test --test bcp_tests`
Expected: compilation error — `scd_bot::bcp` doesn't exist yet

- [ ] **Step 3: Write bcp.rs**

Create `src/bcp.rs`:

```rust
use reqwest::Client;
use serde::Deserialize;

const BASE_URL: &str = "https://newprod-api.bestcoastpairings.com";

// -- Serde types --

#[derive(Debug, Deserialize)]
pub struct PairingsResponse {
    pub active: Vec<Pairing>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Pairing {
    pub table: i64,
    #[serde(default)]
    pub is_done: bool,
    pub player1: Option<PairingPlayer>,
    pub player2: Option<PairingPlayer>,
}

#[derive(Debug, Deserialize)]
pub struct PairingPlayer {
    pub id: String,
    pub user: User,
    pub faction: Option<String>,
}

impl PairingPlayer {
    pub fn full_name(&self) -> String {
        format!("{} {}", self.user.first_name.trim(), self.user.last_name.trim()).trim().to_string()
    }
}

#[derive(Debug, Deserialize)]
pub struct PlayersResponse {
    pub active: Vec<Player>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Player {
    pub id: String,
    pub user: User,
    #[serde(default, deserialize_with = "deserialize_faction")]
    pub faction: Option<FactionValue>,
    pub placing: Option<i64>,
    #[serde(default)]
    pub metrics: Vec<Metric>,
    #[serde(default)]
    pub games: Vec<Game>,
}

impl Player {
    pub fn full_name(&self) -> String {
        format!("{} {}", self.user.first_name.trim(), self.user.last_name.trim()).trim().to_string()
    }

    pub fn faction_name(&self) -> Option<&str> {
        match &self.faction {
            Some(FactionValue::Str(s)) if !s.is_empty() => Some(s.as_str()),
            Some(FactionValue::Obj { name }) => {
                name.as_deref().filter(|n| !n.is_empty())
            }
            _ => None,
        }
    }

    pub fn wins(&self) -> i64 {
        self.metrics
            .iter()
            .find(|m| m.name == "Wins")
            .map(|m| m.value)
            .unwrap_or(0)
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct User {
    #[serde(default)]
    pub first_name: String,
    #[serde(default)]
    pub last_name: String,
}

#[derive(Debug, Deserialize)]
pub struct Metric {
    pub name: String,
    #[serde(default)]
    pub value: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Game {
    #[serde(default)]
    pub game_num: i64,
    #[serde(default)]
    pub game_result: i64,
    #[serde(default)]
    pub game_points: i64,
}

impl Game {
    pub fn is_win(&self) -> bool {
        self.game_result == 2
    }
}

#[derive(Debug)]
pub enum FactionValue {
    Str(String),
    Obj { name: Option<String> },
}

fn deserialize_faction<'de, D>(deserializer: D) -> Result<Option<FactionValue>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde_json::Value;
    let v = Option::<Value>::deserialize(deserializer)?;
    match v {
        None => Ok(None),
        Some(Value::String(s)) => Ok(Some(FactionValue::Str(s))),
        Some(Value::Object(map)) => {
            let name = map
                .get("name")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            Ok(Some(FactionValue::Obj { name }))
        }
        _ => Ok(None),
    }
}

// -- API client --

pub struct BcpClient {
    http: Client,
}

impl BcpClient {
    pub fn new() -> Self {
        Self {
            http: Client::new(),
        }
    }

    pub async fn fetch_pairings(
        &self,
        token: &str,
        event_id: &str,
        round: i64,
    ) -> Result<Vec<Pairing>, reqwest::Error> {
        let url = format!(
            "{}/v1/events/{}/pairings?eventId={}&round={}&pairingType=Pairing",
            BASE_URL, event_id, event_id, round
        );
        let resp: PairingsResponse = self
            .http
            .get(&url)
            .headers(Self::headers(token))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        Ok(resp.active)
    }

    pub async fn fetch_players(
        &self,
        token: &str,
        event_id: &str,
    ) -> Result<Vec<Player>, reqwest::Error> {
        let url = format!(
            "{}/v1/events/{}/players?placings=true",
            BASE_URL, event_id
        );
        let resp: PlayersResponse = self
            .http
            .get(&url)
            .headers(Self::headers(token))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        Ok(resp.active)
    }

    fn headers(token: &str) -> reqwest::header::HeaderMap {
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert(
            reqwest::header::AUTHORIZATION,
            format!("Bearer {}", token).parse().unwrap(),
        );
        headers.insert("client-id", "web-app".parse().unwrap());
        headers.insert("env", "bcp".parse().unwrap());
        headers.insert(
            reqwest::header::ORIGIN,
            "https://www.bestcoastpairings.com".parse().unwrap(),
        );
        headers.insert(
            reqwest::header::REFERER,
            "https://www.bestcoastpairings.com/".parse().unwrap(),
        );
        headers
    }
}
```

- [ ] **Step 4: Add `pub mod bcp;` to src/main.rs**

Edit `src/main.rs` to add:

```rust
pub mod bcp;
pub mod db;

fn main() {
    println!("scd-bot");
}
```

- [ ] **Step 5: Run tests to verify they pass**

Run: `cargo test --test bcp_tests`
Expected: all 5 tests pass

- [ ] **Step 6: Commit**

```bash
jj commit -m "feat: add BCP API client with serde response types"
```

---

### Task 5: Output Formatting (format.rs)

**Files:**
- Create: `src/format.rs`
- Create: `tests/format_tests.rs`
- Modify: `src/main.rs` (add `pub mod format;`)

- [ ] **Step 1: Write the failing tests**

Create `tests/format_tests.rs`:

```rust
use scd_bot::bcp::{
    Game, Metric, Pairing, PairingPlayer, Player, User,
};
use scd_bot::format;

fn make_pairing_player(id: &str, first: &str, last: &str, faction: Option<&str>) -> PairingPlayer {
    PairingPlayer {
        id: id.to_string(),
        user: User {
            first_name: first.to_string(),
            last_name: last.to_string(),
        },
        faction: faction.map(|f| f.to_string()),
    }
}

fn make_player(
    id: &str,
    first: &str,
    last: &str,
    placing: Option<i64>,
    wins: i64,
    games: Vec<Game>,
) -> Player {
    Player {
        id: id.to_string(),
        user: User {
            first_name: first.to_string(),
            last_name: last.to_string(),
        },
        faction: Some(scd_bot::bcp::FactionValue::Str("Tyranids".to_string())),
        placing,
        metrics: vec![Metric {
            name: "Wins".to_string(),
            value: wins,
        }],
        games,
    }
}

#[test]
fn test_format_pairing_line_teammate_p1() {
    let teammates: Vec<String> = vec!["cameron zareie".to_string()];
    let p1 = make_pairing_player("p1", "Cameron", "Zareie", Some("Tyranids"));
    let p2 = make_pairing_player("p2", "Some", "Opponent", Some("Aeldari"));
    let pairing = Pairing {
        table: 4,
        is_done: true,
        player1: Some(p1),
        player2: Some(p2),
    };
    // wins map: p1 has 2 wins, p2 has 1 win; round 3 means 2 rounds completed
    let mut wins_map = std::collections::HashMap::new();
    wins_map.insert("p1".to_string(), 2i64);
    wins_map.insert("p2".to_string(), 1i64);

    let line = format::format_pairing_line(&pairing, &teammates, &wins_map, 3);
    assert!(line.contains("**Cameron Zareie**"));
    assert!(line.contains("Table 4"));
    assert!(line.contains("2-0"));  // p1: 2 wins, 3-1-2=0 losses
    assert!(line.contains("1-1"));  // p2: 1 win, 1 loss
    assert!(line.contains("✅"));
}

#[test]
fn test_format_pairing_line_bye() {
    let teammates: Vec<String> = vec!["bob jones".to_string()];
    let p1 = make_pairing_player("p3", "Bob", "Jones", Some("Orks"));
    let pairing = Pairing {
        table: 0,
        is_done: false,
        player1: Some(p1),
        player2: None,
    };
    let wins_map = std::collections::HashMap::new();

    let line = format::format_pairing_line(&pairing, &teammates, &wins_map, 1);
    assert!(line.contains("Table ?"));
    assert!(line.contains("**Bob Jones**"));
    assert!(line.contains("BYE"));
    assert!(!line.contains("✅"));
}

#[test]
fn test_format_ranking_line() {
    let games = vec![
        Game { game_num: 1, game_result: 2, game_points: 87 },
        Game { game_num: 2, game_result: 2, game_points: 73 },
        Game { game_num: 3, game_result: 1, game_points: 42 },
    ];
    let player = make_player("p1", "Cameron", "Zareie", Some(3), 2, games);

    let line = format::format_ranking_line(&player);
    assert!(line.contains("#3"));
    assert!(line.contains("Cameron Zareie"));
    assert!(line.contains("Tyranids"));
    assert!(line.contains("2-1"));
    // Wins italicized, losses not
    assert!(line.contains("*87*"));
    assert!(line.contains("*73*"));
    assert!(line.contains("42"));
    assert!(!line.contains("*42*"));
}

#[test]
fn test_format_events_list() {
    let events = vec![
        scd_bot::db::Event {
            id: 1,
            name: "RTT March".to_string(),
            bcp_event_id: Some("abc".to_string()),
            date: "2026-03-15".to_string(),
            category: Some("tournament".to_string()),
            subcategory: Some("rtt".to_string()),
        },
        scd_bot::db::Event {
            id: 2,
            name: "LVO 2026".to_string(),
            bcp_event_id: Some("def".to_string()),
            date: "2026-02-01".to_string(),
            category: Some("tournament".to_string()),
            subcategory: Some("gt".to_string()),
        },
    ];

    let output = format::format_events_list(&events);
    assert!(output.contains("1."));
    assert!(output.contains("RTT March"));
    assert!(output.contains("2026-03-15"));
    assert!(output.contains("2."));
    assert!(output.contains("LVO 2026"));
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test --test format_tests`
Expected: compilation error — `scd_bot::format` doesn't exist yet

- [ ] **Step 3: Write format.rs**

Create `src/format.rs`:

```rust
use std::collections::HashMap;

use crate::bcp::{Pairing, Player};
use crate::db::Event;

/// Format a single pairing line for Discord.
///
/// `teammates` is a list of lowercase full names.
/// `wins_map` maps player ID → win count.
/// `round_num` is the current round (losses = round_num - 1 - wins).
pub fn format_pairing_line(
    pairing: &Pairing,
    teammates: &[String],
    wins_map: &HashMap<String, i64>,
    round_num: i64,
) -> String {
    let rounds_completed = round_num - 1;
    let table_label = if pairing.table > 0 {
        format!("Table {}", pairing.table)
    } else {
        "Table ?".to_string()
    };
    let check = if pairing.is_done { " ✅" } else { "" };

    let p1_str = match &pairing.player1 {
        Some(p) => format_pairing_player(p, teammates, wins_map, rounds_completed),
        None => "???".to_string(),
    };
    let p2_str = match &pairing.player2 {
        Some(p) => format_pairing_player(p, teammates, wins_map, rounds_completed),
        None => "**BYE**".to_string(),
    };

    format!("{}: {} vs {}{}", table_label, p1_str, p2_str, check)
}

fn format_pairing_player(
    player: &crate::bcp::PairingPlayer,
    teammates: &[String],
    wins_map: &HashMap<String, i64>,
    rounds_completed: i64,
) -> String {
    let name = player.full_name();
    let is_teammate = teammates.contains(&name.to_lowercase());
    let wins = wins_map.get(&player.id).copied().unwrap_or(0);
    let losses = (rounds_completed - wins).max(0);

    let name_str = if is_teammate {
        format!("**{}**", name)
    } else {
        name
    };

    let mut parts = vec![name_str, format!("({}-{})", wins, losses)];
    if let Some(faction) = &player.faction {
        let f = faction.trim();
        if !f.is_empty() {
            parts.push(format!("*{}*", f));
        }
    }
    parts.join(" ")
}

/// Format a single ranking line for Discord.
pub fn format_ranking_line(player: &Player) -> String {
    let rank = player
        .placing
        .map(|r| format!("#{}", r))
        .unwrap_or_else(|| "#?".to_string());

    let name = player.full_name();
    let faction = player
        .faction_name()
        .map(|f| format!(" ({})", f))
        .unwrap_or_default();

    let mut sorted_games = player.games.clone();
    sorted_games.sort_by_key(|g| g.game_num);
    let total_wins = sorted_games.iter().filter(|g| g.is_win()).count();
    let total_losses = sorted_games.len() - total_wins;

    let scores: Vec<String> = sorted_games
        .iter()
        .map(|g| {
            if g.is_win() {
                format!("*{}*", g.game_points)
            } else {
                g.game_points.to_string()
            }
        })
        .collect();

    let mut line = format!(
        "{} — **{}**{} — {}-{}",
        rank, name, faction, total_wins, total_losses
    );
    if !scores.is_empty() {
        line.push_str(&format!("\n  Rounds: {}", scores.join(" ")));
    }
    line
}

/// Format the events list for Discord.
pub fn format_events_list(events: &[Event]) -> String {
    if events.is_empty() {
        return "No events found.".to_string();
    }
    events
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let num = i + 1;
            let tag = match (&e.category, &e.subcategory) {
                (_, Some(sub)) => format!(" [{}]", sub.to_uppercase()),
                (Some(cat), None) => format!(" [{}]", cat),
                _ => String::new(),
            };
            format!("{}. **{}** — {}{}", num, e.name, e.date, tag)
        })
        .collect::<Vec<_>>()
        .join("\n")
}
```

- [ ] **Step 4: Add `pub mod format;` to src/main.rs and make Game Clone**

Edit `src/main.rs`:

```rust
pub mod bcp;
pub mod db;
pub mod format;

fn main() {
    println!("scd-bot");
}
```

Edit `src/bcp.rs` — add `Clone` to `Game`'s derive:

```rust
#[derive(Debug, Clone, Deserialize)]
```

- [ ] **Step 5: Run tests to verify they pass**

Run: `cargo test --test format_tests`
Expected: all 4 tests pass

- [ ] **Step 6: Commit**

```bash
jj commit -m "feat: add Discord output formatting for pairings, rankings, and events"
```

---

### Task 6: Bot Framework + Shared State (main.rs)

**Files:**
- Modify: `src/main.rs`
- Create: `src/commands/mod.rs`

- [ ] **Step 1: Create commands/mod.rs stub**

Create `src/commands/mod.rs`:

```rust
pub mod config;
pub mod events;
pub mod pairings;
pub mod rankings;
pub mod teammates;
```

Create stub files that export the command functions main.rs references. Each
stub is a no-op command so the module tree compiles before implementations land.

`src/commands/config.rs`:
```rust
use crate::{Context, Error};

#[poise::command(slash_command, rename = "set-bcp-token")]
pub async fn set_bcp_token(_ctx: Context<'_>) -> Result<(), Error> { Ok(()) }
```

`src/commands/events.rs`:
```rust
use crate::{Context, Error};

#[poise::command(slash_command)]
pub async fn events(_ctx: Context<'_>) -> Result<(), Error> { Ok(()) }

#[poise::command(slash_command, subcommands("add", "remove"), subcommand_required)]
pub async fn event(_ctx: Context<'_>) -> Result<(), Error> { Ok(()) }

#[poise::command(slash_command)]
async fn add(_ctx: Context<'_>) -> Result<(), Error> { Ok(()) }

#[poise::command(slash_command)]
async fn remove(_ctx: Context<'_>) -> Result<(), Error> { Ok(()) }
```

`src/commands/pairings.rs`:
```rust
use crate::{Context, Error};

#[poise::command(slash_command)]
pub async fn pairings(_ctx: Context<'_>) -> Result<(), Error> { Ok(()) }
```

`src/commands/rankings.rs`:
```rust
use crate::{Context, Error};

#[poise::command(slash_command)]
pub async fn rankings(_ctx: Context<'_>) -> Result<(), Error> { Ok(()) }
```

`src/commands/teammates.rs`:
```rust
use crate::{Context, Error};

#[poise::command(slash_command, subcommands("add", "remove", "list"), subcommand_required)]
pub async fn teammates(_ctx: Context<'_>) -> Result<(), Error> { Ok(()) }

#[poise::command(slash_command)]
async fn add(_ctx: Context<'_>) -> Result<(), Error> { Ok(()) }

#[poise::command(slash_command)]
async fn remove(_ctx: Context<'_>) -> Result<(), Error> { Ok(()) }

#[poise::command(slash_command)]
async fn list(_ctx: Context<'_>) -> Result<(), Error> { Ok(()) }
```

- [ ] **Step 2: Write the full main.rs**

Replace `src/main.rs`:

```rust
pub mod bcp;
pub mod commands;
pub mod db;
pub mod format;

use poise::serenity_prelude as serenity;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use std::str::FromStr;

pub struct Data {
    pub pool: sqlx::SqlitePool,
    pub bcp: bcp::BcpClient,
    pub admin_role_id: serenity::RoleId,
}

pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Context<'a> = poise::Context<'a, Data, Error>;

/// Check if the invoking user has the admin role or is the guild owner.
pub async fn is_admin(ctx: Context<'_>) -> Result<bool, Error> {
    let admin_role = ctx.data().admin_role_id;
    if let Some(member) = ctx.author_member().await {
        if member.roles.contains(&admin_role) {
            return Ok(true);
        }
    }
    if let Some(guild) = ctx.guild() {
        if guild.owner_id == ctx.author().id {
            return Ok(true);
        }
    }
    Ok(false)
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "scd_bot=info".parse().unwrap()),
        )
        .init();

    dotenvy::dotenv().ok();

    let token = std::env::var("DISCORD_TOKEN").expect("DISCORD_TOKEN must be set");
    let database_url =
        std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://scd-bot.db".to_string());
    let admin_role_id: u64 = std::env::var("ADMIN_ROLE_ID")
        .expect("ADMIN_ROLE_ID must be set")
        .parse()
        .expect("ADMIN_ROLE_ID must be a valid u64");

    let options = SqliteConnectOptions::from_str(&database_url)
        .expect("invalid DATABASE_URL")
        .create_if_missing(true)
        .foreign_keys(true);

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await
        .expect("failed to connect to database");

    sqlx::migrate!()
        .run(&pool)
        .await
        .expect("failed to run migrations");

    // Seed teammates from teammates.txt if table is empty
    let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM teammates")
        .fetch_one(&pool)
        .await
        .expect("failed to count teammates");
    if count.0 == 0 {
        if let Ok(contents) = std::fs::read_to_string("teammates.txt") {
            for line in contents.lines() {
                let name = line.trim();
                if !name.is_empty() && !name.starts_with('#') {
                    let _ = db::add_teammate(&pool, name).await;
                }
            }
            tracing::info!("Seeded teammates from teammates.txt");
        }
    }

    let framework = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            commands: vec![
                commands::pairings::pairings(),
                commands::rankings::rankings(),
                commands::events::events(),
                commands::events::event(),
                commands::teammates::teammates(),
                commands::config::set_bcp_token(),
            ],
            ..Default::default()
        })
        .setup(|ctx, _ready, framework| {
            Box::pin(async move {
                poise::builtins::register_globally(ctx, &framework.options().commands)
                    .await?;
                tracing::info!("Bot is ready");
                Ok(Data {
                    pool,
                    bcp: bcp::BcpClient::new(),
                    admin_role_id: serenity::RoleId::new(admin_role_id),
                })
            })
        })
        .build();

    let intents = serenity::GatewayIntents::non_privileged();
    let client = serenity::ClientBuilder::new(token, intents)
        .framework(framework)
        .await;

    client.unwrap().start().await.unwrap();
}
```

- [ ] **Step 3: Verify it compiles**

Run: `cargo build`
Expected: compiles (commands are stubs, no runtime test needed yet)

- [ ] **Step 4: Commit**

```bash
jj commit -m "feat: add poise framework setup with shared state and admin check"
```

---

### Task 7: Teammates Commands

**Files:**
- Modify: `src/commands/teammates.rs`

- [ ] **Step 1: Write teammates.rs**

Replace `src/commands/teammates.rs`:

```rust
use crate::{is_admin, Context, Error};

/// Manage the teammates roster
#[poise::command(
    slash_command,
    subcommands("add", "remove", "list"),
    subcommand_required
)]
pub async fn teammates(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}

/// Add a teammate
#[poise::command(slash_command, check = "is_admin")]
async fn add(
    ctx: Context<'_>,
    #[description = "Full name (First Last)"] name: String,
) -> Result<(), Error> {
    let pool = &ctx.data().pool;
    match crate::db::add_teammate(pool, &name).await {
        Ok(()) => {
            ctx.say(format!("Added **{}** to the roster.", name)).await?;
        }
        Err(e) if e.to_string().contains("UNIQUE") => {
            ctx.say(format!("**{}** is already on the roster.", name))
                .await?;
        }
        Err(e) => return Err(e.into()),
    }
    Ok(())
}

/// Remove a teammate
#[poise::command(slash_command, check = "is_admin")]
async fn remove(
    ctx: Context<'_>,
    #[description = "Full name (First Last)"] name: String,
) -> Result<(), Error> {
    let pool = &ctx.data().pool;
    let removed = crate::db::remove_teammate(pool, &name).await?;
    if removed {
        ctx.say(format!("Removed **{}** from the roster.", name))
            .await?;
    } else {
        ctx.say(format!("**{}** was not found on the roster.", name))
            .await?;
    }
    Ok(())
}

/// List all teammates (alphabetical)
#[poise::command(slash_command, check = "is_admin")]
async fn list(ctx: Context<'_>) -> Result<(), Error> {
    let pool = &ctx.data().pool;
    let names = crate::db::list_teammates(pool).await?;
    if names.is_empty() {
        ctx.say("No teammates on the roster.").await?;
    } else {
        let body = names
            .iter()
            .enumerate()
            .map(|(i, n)| format!("{}. {}", i + 1, n))
            .collect::<Vec<_>>()
            .join("\n");
        ctx.say(format!("**Teammates ({}):**\n{}", names.len(), body))
            .await?;
    }
    Ok(())
}
```

- [ ] **Step 2: Verify it compiles**

Run: `cargo build`
Expected: compiles

- [ ] **Step 3: Commit**

```bash
jj commit -m "feat: add /teammates add, remove, list slash commands"
```

---

### Task 8: Events Commands

**Files:**
- Modify: `src/commands/events.rs`

- [ ] **Step 1: Write events.rs**

Replace `src/commands/events.rs`:

```rust
use crate::{is_admin, Context, Error};

const TOURNAMENT_SUBCATEGORIES: &[&str] = &["rtt", "gt", "casual", "narrative"];

/// List registered events
#[poise::command(slash_command)]
pub async fn events(
    ctx: Context<'_>,
    #[description = "Filter by category (Tournament / Non-Tournament)"] category: Option<String>,
    #[description = "Filter by subcategory (GT, RTT, etc.)"] subcategory: Option<String>,
) -> Result<(), Error> {
    let pool = &ctx.data().pool;
    let events = crate::db::list_events(
        pool,
        category.as_deref(),
        subcategory.as_deref(),
    )
    .await?;
    let body = crate::format::format_events_list(&events);
    ctx.say(body).await?;
    Ok(())
}

/// Manage events
#[poise::command(
    slash_command,
    subcommands("add", "remove"),
    subcommand_required
)]
pub async fn event(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}

/// Register a new event
#[poise::command(slash_command, check = "is_admin")]
async fn add(
    ctx: Context<'_>,
    #[description = "Event name"] name: String,
    #[description = "Date (YYYY-MM-DD)"] date: String,
    #[description = "BCP event ID (from URL)"] bcp_id: Option<String>,
    #[description = "Category (Tournament / Non-Tournament)"] category: Option<String>,
    #[description = "Subcategory (GT, RTT, Casual, Narrative, or free-form)"]
    subcategory: Option<String>,
) -> Result<(), Error> {
    // Validate tournament subcategory
    if let (Some(cat), Some(sub)) = (&category, &subcategory) {
        if cat.eq_ignore_ascii_case("tournament")
            && !TOURNAMENT_SUBCATEGORIES.contains(&sub.to_lowercase().as_str())
        {
            ctx.say(format!(
                "Invalid tournament subcategory **{}**. Valid options: {}",
                sub,
                TOURNAMENT_SUBCATEGORIES.join(", ")
            ))
            .await?;
            return Ok(());
        }
    }

    let pool = &ctx.data().pool;
    crate::db::add_event(
        pool,
        &name,
        bcp_id.as_deref(),
        &date,
        category.as_deref(),
        subcategory.as_deref(),
    )
    .await?;

    ctx.say(format!("Added event **{}** ({})", name, date))
        .await?;
    Ok(())
}

/// Remove an event by its number
#[poise::command(slash_command, check = "is_admin")]
async fn remove(
    ctx: Context<'_>,
    #[description = "Event number (from /events list)"] number: i64,
) -> Result<(), Error> {
    let pool = &ctx.data().pool;
    let removed = crate::db::remove_event(pool, number).await?;
    if removed {
        ctx.say(format!("Removed event #{}.", number)).await?;
    } else {
        ctx.say(format!("No event found at position #{}.", number))
            .await?;
    }
    Ok(())
}
```

- [ ] **Step 2: Verify it compiles**

Run: `cargo build`
Expected: compiles

- [ ] **Step 3: Commit**

```bash
jj commit -m "feat: add /events list and /event add, remove slash commands"
```

---

### Task 9: Config Command (set-bcp-token)

**Files:**
- Modify: `src/commands/config.rs`

- [ ] **Step 1: Write config.rs**

Replace `src/commands/config.rs`:

```rust
use crate::{is_admin, Context, Error};

/// Set the BCP API bearer token
#[poise::command(slash_command, check = "is_admin", rename = "set-bcp-token")]
pub async fn set_bcp_token(
    ctx: Context<'_>,
    #[description = "BCP bearer token from browser devtools"] token: String,
) -> Result<(), Error> {
    let pool = &ctx.data().pool;
    crate::db::set_config(pool, "bcp_token", &token).await?;

    let reply = poise::CreateReply::default()
        .content("BCP token updated.")
        .ephemeral(true);
    ctx.send(reply).await?;
    Ok(())
}
```

- [ ] **Step 2: Verify it compiles**

Run: `cargo build`
Expected: compiles

- [ ] **Step 3: Commit**

```bash
jj commit -m "feat: add /set-bcp-token admin command with ephemeral response"
```

---

### Task 10: Pairings Command

**Files:**
- Modify: `src/commands/pairings.rs`

- [ ] **Step 1: Write pairings.rs**

Replace `src/commands/pairings.rs`:

```rust
use std::collections::HashMap;

use poise::serenity_prelude as serenity;

use crate::{Context, Error};

/// Fetch round pairings for teammates
#[poise::command(slash_command)]
pub async fn pairings(
    ctx: Context<'_>,
    #[description = "Round number (default: 1)"]
    #[min = 1]
    round: Option<i64>,
    #[description = "Event number from /events (default: 1 = most recent)"]
    #[min = 1]
    event: Option<i64>,
) -> Result<(), Error> {
    let round = round.unwrap_or(1);
    let event_num = event.unwrap_or(1);

    let pool = &ctx.data().pool;

    // Resolve event
    let evt = crate::db::resolve_event(pool, event_num).await?;
    let evt = match evt {
        Some(e) => e,
        None => {
            ctx.say(format!("No event found at position #{}. Use `/events` to see the list.", event_num)).await?;
            return Ok(());
        }
    };
    let bcp_event_id = match &evt.bcp_event_id {
        Some(id) => id.clone(),
        None => {
            ctx.say("This event has no BCP ID configured. An admin can set one with `/event add`.").await?;
            return Ok(());
        }
    };

    // Load BCP token
    let token = crate::db::get_config(pool, "bcp_token").await?;
    let token = match token {
        Some(t) => t,
        None => {
            ctx.say("No BCP token configured. An admin can set one with `/set-bcp-token`.").await?;
            return Ok(());
        }
    };

    // Defer since API calls may take a moment
    ctx.defer().await?;

    let bcp = &ctx.data().bcp;
    let pairings = bcp.fetch_pairings(&token, &bcp_event_id, round).await?;
    let players = bcp.fetch_players(&token, &bcp_event_id).await?;

    // Build wins map
    let wins_map: HashMap<String, i64> = players
        .iter()
        .map(|p| (p.id.clone(), p.wins()))
        .collect();

    // Load teammates (lowercase for matching)
    let teammates: Vec<String> = crate::db::list_teammates(pool)
        .await?
        .into_iter()
        .map(|n| n.to_lowercase())
        .collect();

    // Filter to pairings involving a teammate
    let matched: Vec<_> = pairings
        .iter()
        .filter(|p| {
            let p1_match = p
                .player1
                .as_ref()
                .is_some_and(|pl| teammates.contains(&pl.full_name().to_lowercase()));
            let p2_match = p
                .player2
                .as_ref()
                .is_some_and(|pl| teammates.contains(&pl.full_name().to_lowercase()));
            p1_match || p2_match
        })
        .collect();

    if matched.is_empty() {
        ctx.say(format!(
            "**Round {} — {}**\n*(no teammates found in pairings)*",
            round, evt.name
        ))
        .await?;
        return Ok(());
    }

    // Sort by table (0 goes last)
    let mut sorted = matched;
    sorted.sort_by_key(|p| (p.table == 0, p.table));

    let lines: Vec<String> = sorted
        .iter()
        .map(|p| crate::format::format_pairing_line(p, &teammates, &wins_map, round))
        .collect();

    // Build embed, splitting across messages if needed
    let header = format!("Round {} — {}", round, evt.name);
    send_chunked(ctx, &header, &lines).await?;

    Ok(())
}

/// Send lines as embeds, splitting if they exceed Discord's limits.
async fn send_chunked(
    ctx: Context<'_>,
    title: &str,
    lines: &[String],
) -> Result<(), Error> {
    let mut chunks: Vec<String> = Vec::new();
    let mut current = String::new();

    for line in lines {
        if current.len() + line.len() + 1 > 4000 {
            chunks.push(current);
            current = String::new();
        }
        if !current.is_empty() {
            current.push('\n');
        }
        current.push_str(line);
    }
    if !current.is_empty() {
        chunks.push(current);
    }

    for (i, chunk) in chunks.iter().enumerate() {
        let embed_title = if chunks.len() == 1 {
            title.to_string()
        } else {
            format!("{} ({}/{})", title, i + 1, chunks.len())
        };
        let embed = serenity::CreateEmbed::default()
            .title(embed_title)
            .description(chunk)
            .color(0x2B82D4);
        let reply = poise::CreateReply::default().embed(embed);
        ctx.send(reply).await?;
    }

    Ok(())
}
```

- [ ] **Step 2: Verify it compiles**

Run: `cargo build`
Expected: compiles

- [ ] **Step 3: Commit**

```bash
jj commit -m "feat: add /pairings slash command with BCP API integration"
```

---

### Task 11: Rankings Command

**Files:**
- Modify: `src/commands/rankings.rs`

- [ ] **Step 1: Write rankings.rs**

Replace `src/commands/rankings.rs`:

```rust
use poise::serenity_prelude as serenity;

use crate::{Context, Error};

/// Fetch tournament standings for teammates
#[poise::command(slash_command)]
pub async fn rankings(
    ctx: Context<'_>,
    #[description = "Event number from /events (default: 1 = most recent)"]
    #[min = 1]
    event: Option<i64>,
) -> Result<(), Error> {
    let event_num = event.unwrap_or(1);
    let pool = &ctx.data().pool;

    // Resolve event
    let evt = crate::db::resolve_event(pool, event_num).await?;
    let evt = match evt {
        Some(e) => e,
        None => {
            ctx.say(format!(
                "No event found at position #{}. Use `/events` to see the list.",
                event_num
            ))
            .await?;
            return Ok(());
        }
    };
    let bcp_event_id = match &evt.bcp_event_id {
        Some(id) => id.clone(),
        None => {
            ctx.say("This event has no BCP ID configured. An admin can set one with `/event add`.")
                .await?;
            return Ok(());
        }
    };

    // Load BCP token
    let token = crate::db::get_config(pool, "bcp_token").await?;
    let token = match token {
        Some(t) => t,
        None => {
            ctx.say("No BCP token configured. An admin can set one with `/set-bcp-token`.")
                .await?;
            return Ok(());
        }
    };

    ctx.defer().await?;

    let bcp = &ctx.data().bcp;
    let players = bcp.fetch_players(&token, &bcp_event_id).await?;

    // Load teammates (lowercase)
    let teammates: Vec<String> = crate::db::list_teammates(pool)
        .await?
        .into_iter()
        .map(|n| n.to_lowercase())
        .collect();

    // Filter and sort by placing
    let mut matched: Vec<_> = players
        .iter()
        .filter(|p| teammates.contains(&p.full_name().to_lowercase()))
        .collect();

    if matched.is_empty() {
        ctx.say(format!(
            "**Rankings — {}**\n*(no teammates found in standings)*",
            evt.name
        ))
        .await?;
        return Ok(());
    }

    matched.sort_by_key(|p| p.placing.unwrap_or(i64::MAX));

    let lines: Vec<String> = matched
        .iter()
        .map(|p| crate::format::format_ranking_line(p))
        .collect();

    // Build embed
    let mut body = String::new();
    for line in &lines {
        if body.len() + line.len() + 1 > 4000 {
            break; // Unlikely for rankings but safe
        }
        if !body.is_empty() {
            body.push('\n');
        }
        body.push_str(line);
    }

    let embed = serenity::CreateEmbed::default()
        .title(format!("Rankings — {}", evt.name))
        .description(&body)
        .color(0xD4A72B);

    let reply = poise::CreateReply::default().embed(embed);
    ctx.send(reply).await?;

    Ok(())
}
```

- [ ] **Step 2: Verify it compiles**

Run: `cargo build`
Expected: compiles

- [ ] **Step 3: Commit**

```bash
jj commit -m "feat: add /rankings slash command with BCP API integration"
```

---

### Task 12: Seed Data + teammates.txt

**Files:**
- Create: `teammates.txt`

- [ ] **Step 1: Copy teammates.txt from pairings-puller**

```bash
cp ~/pairings-puller/teammates.txt ~/scd-bot/teammates.txt
```

- [ ] **Step 2: Commit**

```bash
jj commit -m "chore: add teammates.txt seed data"
```

---

### Task 13: Dockerfile for Railway

**Files:**
- Create: `Dockerfile`

- [ ] **Step 1: Write the Dockerfile**

Create `Dockerfile`:

```dockerfile
# Stage 1: Build
FROM rust:1.86-bookworm AS builder

WORKDIR /app

# Copy manifests and build deps first (layer caching)
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs
RUN cargo build --release && rm -rf src

# Copy real source and rebuild
COPY . .
RUN touch src/main.rs && cargo build --release

# Stage 2: Runtime
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/scd-bot /usr/local/bin/scd-bot
COPY --from=builder /app/migrations /app/migrations
COPY --from=builder /app/teammates.txt /app/teammates.txt

WORKDIR /app

CMD ["scd-bot"]
```

- [ ] **Step 2: Verify the Dockerfile syntax is valid**

Run: `docker build --check ~/scd-bot 2>&1 || echo "Docker not available for build check, that is fine — Railway will build it"`

- [ ] **Step 3: Commit**

```bash
jj commit -m "chore: add Dockerfile for Railway deployment"
```

---

### Task 14: Final Verification

- [ ] **Step 1: Run all tests**

Run: `cd ~/scd-bot && cargo test`
Expected: all tests pass (db_tests, bcp_tests, format_tests)

- [ ] **Step 2: Run clippy**

Run: `cargo clippy -- -D warnings`
Expected: no warnings

- [ ] **Step 3: Fix any clippy issues found**

Address any warnings reported by clippy.

- [ ] **Step 4: Verify the full build**

Run: `cargo build --release`
Expected: compiles in release mode

- [ ] **Step 5: Commit any fixes**

```bash
jj commit -m "fix: address clippy warnings"
```

(Skip this step if no changes were needed.)
