use crate::{is_admin, Context, Error};

/// Manage the teammates roster
#[poise::command(slash_command, subcommands("add", "remove", "list"), subcommand_required)]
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
