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
    let mut wins_map = std::collections::HashMap::new();
    wins_map.insert("p1".to_string(), 2i64);
    wins_map.insert("p2".to_string(), 1i64);

    let line = format::format_pairing_line(&pairing, &teammates, &wins_map, 3);
    assert!(line.contains("**Cameron Zareie**"));
    assert!(line.contains("Table 4"));
    assert!(line.contains("2-0"));
    assert!(line.contains("1-1"));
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
