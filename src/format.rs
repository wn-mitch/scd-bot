use std::collections::HashMap;

use crate::bcp::{Pairing, Player};
use crate::db::Event;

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
