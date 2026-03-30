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
    let events =
        crate::db::list_events(pool, category.as_deref(), subcategory.as_deref()).await?;
    let body = crate::format::format_events_list(&events);
    ctx.say(body).await?;
    Ok(())
}

/// Manage events
#[poise::command(slash_command, subcommands("add", "remove"), subcommand_required)]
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
    #[description = "Subcategory (GT, RTT, Casual, Narrative, or free-form)"] subcategory: Option<
        String,
    >,
) -> Result<(), Error> {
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
