use poise::serenity_prelude as serenity;
use scd_bot::{bcp, commands, db};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use std::str::FromStr;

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
        .setup(move |ctx, _ready, framework| {
            Box::pin(async move {
                poise::builtins::register_globally(ctx, &framework.options().commands).await?;
                tracing::info!("Bot is ready");
                Ok(scd_bot::Data {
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
