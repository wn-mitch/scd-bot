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

    let event = scd_bot::db::resolve_event(&pool, 1).await.unwrap().unwrap();
    assert_eq!(event.name, "Newer");
    assert_eq!(event.bcp_event_id.as_deref(), Some("new1"));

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

    scd_bot::db::set_config(&pool, "bcp_token", "tok456").await.unwrap();
    let val = scd_bot::db::get_config(&pool, "bcp_token").await.unwrap();
    assert_eq!(val.as_deref(), Some("tok456"));
}
