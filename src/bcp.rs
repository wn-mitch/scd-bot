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
        format!("{} {}", self.user.first_name.trim(), self.user.last_name.trim())
            .trim()
            .to_string()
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
        format!("{} {}", self.user.first_name.trim(), self.user.last_name.trim())
            .trim()
            .to_string()
    }

    pub fn faction_name(&self) -> Option<&str> {
        match &self.faction {
            Some(FactionValue::Str(s)) if !s.is_empty() => Some(s.as_str()),
            Some(FactionValue::Obj { name }) => name.as_deref().filter(|n| !n.is_empty()),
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

#[derive(Debug, Clone, Deserialize)]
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

impl Default for BcpClient {
    fn default() -> Self {
        Self {
            http: Client::new(),
        }
    }
}

impl BcpClient {
    pub fn new() -> Self {
        Self::default()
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
