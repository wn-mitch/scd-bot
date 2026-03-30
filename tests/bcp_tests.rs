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
