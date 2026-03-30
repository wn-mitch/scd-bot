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
    let pairings = bcp.fetch_pairings(&token, &bcp_event_id, round).await?;
    let players = bcp.fetch_players(&token, &bcp_event_id).await?;

    let wins_map: HashMap<String, i64> = players.iter().map(|p| (p.id.clone(), p.wins())).collect();

    let teammates: Vec<String> = crate::db::list_teammates(pool)
        .await?
        .into_iter()
        .map(|n| n.to_lowercase())
        .collect();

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

    let mut sorted = matched;
    sorted.sort_by_key(|p| (p.table == 0, p.table));

    let lines: Vec<String> = sorted
        .iter()
        .map(|p| crate::format::format_pairing_line(p, &teammates, &wins_map, round))
        .collect();

    let header = format!("Round {} — {}", round, evt.name);
    send_chunked(ctx, &header, &lines).await?;
    Ok(())
}

async fn send_chunked(ctx: Context<'_>, title: &str, lines: &[String]) -> Result<(), Error> {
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
