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

    let teammates: Vec<String> = crate::db::list_teammates(pool)
        .await?
        .into_iter()
        .map(|n| n.to_lowercase())
        .collect();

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

    let mut body = String::new();
    for line in &lines {
        if body.len() + line.len() + 1 > 4000 {
            break;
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
