# scd-bot: Discord Bot for Tournament Pairings

## Context

SCD uses Best Coast Pairings (BCP) for tournament management. Currently, pulling
pairings and rankings for the team requires running a Python script locally,
copying a bearer token from the browser, and pasting output into Discord. This
bot automates that workflow: anyone in the server can query pairings and rankings
via slash commands, and admins manage the teammates list and event calendar
directly from Discord.

## Stack

- **Language:** Rust
- **Discord framework:** poise (on top of serenity)
- **Async runtime:** tokio
- **HTTP client:** reqwest
- **Database:** SQLite via sqlx
- **Deployment:** Railway.app (Dockerfile, persistent volume for SQLite)
- **VCS:** jj (git-compatible, deploys via `jj git push`)

## Data Model

Three tables plus a key-value config store.

```sql
CREATE TABLE teammates (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL UNIQUE COLLATE NOCASE
);

CREATE TABLE events (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    bcp_event_id TEXT,           -- nullable; non-tournament events may not have one
    date TEXT NOT NULL,           -- ISO 8601 date, used for ordering
    category TEXT,               -- optional: "tournament" or "non-tournament"
    subcategory TEXT             -- optional: tournament: "rtt","gt","casual","narrative"
                                --           non-tournament: free-form ("swap-meet", etc.)
);

CREATE TABLE config (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
-- Known keys: bcp_token
```

## Commands

All commands are Discord slash commands. Admin commands require a configurable
Discord role (set via `ADMIN_ROLE_ID` env var) or guild owner status.

### Public Commands

#### `/pairings [round] [event]`

Fetch and display round pairings for teammates at a given event.

- `round`: integer, default 1
- `event`: integer, default 1 (most recent event by date)

**Flow:**
1. Resolve event number to BCP event ID (events ordered by date descending;
   1 = most recent). If the event has no `bcp_event_id`, return an error:
   "This event has no BCP ID configured. Use `/event add` to set one."
2. Load BCP token from `config` table. If missing, return an error:
   "No BCP token configured. An admin can set one with `/set-bcp-token`."
3. `GET /v1/events/{eventId}/pairings?round={round}&pairingType=Pairing`
4. `GET /v1/events/{eventId}/players?placings=true` (for win/loss records)
5. Load all teammates from `teammates` table
6. Filter pairings to matches involving a teammate (case-insensitive name match)
7. Sort by table number (table 0 / unassigned last)
8. Format as Discord embed:
   - Teammate name in **bold**, opponent name plain
   - Table number (or "Table ?" for unassigned)
   - Win-loss record (losses = rounds_completed - wins)
   - Checkmark emoji for completed matches

#### `/rankings [event]`

Fetch and display teammate standings.

- `event`: integer, default 1 (most recent)

**Flow:**
1. Resolve event number to BCP event ID (same error handling as `/pairings`)
2. Load BCP token, fetch players with placings
3. Filter to teammates, sort by placing
4. Format as Discord embed:
   - Rank, name, faction, W-L record
   - Per-round game scores (italicize wins)

#### `/events [category] [subcategory]`

List registered events, ordered by date descending, numbered starting at 1.

- `category`: optional filter — "Tournament" or "Non-Tournament"
- `subcategory`: optional filter — e.g. "GT", "RTT", "Play Day"

Display: number, name, date, category/subcategory tag (if set).
Events without a category are always shown unless a filter is active.

### Admin Commands

#### `/event add <name> <date> [bcp_id] [category] [subcategory]`

Register a new event. `date` is ISO 8601 (YYYY-MM-DD).

- `bcp_id`: optional — BCP event ID. Required for `/pairings` and `/rankings`
  to work on this event.
- `category`: optional choice — "Tournament" or "Non-Tournament"
- `subcategory`: optional string — for tournaments: RTT, GT, Casual, Narrative.
  For non-tournament: free-form (Swap Meet, Play Day, etc.). The bot validates
  that tournament events use a known subcategory and rejects invalid values.

#### `/event remove <event>`

Remove an event by its number (position in date-descending list).

#### `/teammates add <name>`

Add a teammate. Name stored as-is, matched case-insensitively.

#### `/teammates remove <name>`

Remove a teammate by name (case-insensitive match).

#### `/teammates list`

List all teammates, sorted alphabetically. Admin-only.

#### `/set-bcp-token <token>`

Store a new BCP bearer token in the `config` table. The bot's response is
ephemeral (only visible to the invoker) so the token doesn't leak into chat.

## BCP API Client

`BcpClient` struct with:
- `reqwest::Client` (shared, connection-pooled)
- Methods: `fetch_pairings(token, event_id, round)` and
  `fetch_players(token, event_id)`
- Base URL: `https://newprod-api.bestcoastpairings.com`
- Auth: `Authorization: Bearer {token}` header

Response types are deserialized with serde. Only the fields we use are mapped;
unknown fields are ignored (`#[serde(deny_unknown_fields)]` is NOT used).

## Output Formatting

Pairings and rankings are formatted as Discord embeds.

**Pairings embed fields (one per match):**
```
Table 4: **Cameron Z.** (Tyranids, 2-0) vs Opponent Name (Aeldari, 1-1) ✅
```

**Rankings embed fields:**
```
#3 — **Cameron Z.** (Tyranids) — 4-1
  Rounds: *87* *73* 42 *91* *68*
```
(Italicized scores = wins)

If the output exceeds Discord's embed limit (4096 chars / 25 fields), split
across multiple messages.

## Project Structure

```
scd-bot/
├── Cargo.toml
├── Dockerfile
├── .env.example
├── migrations/
│   └── 20260330_initial.sql
├── src/
│   ├── main.rs            # Entry point, poise framework setup, env loading
│   ├── commands/
│   │   ├── mod.rs
│   │   ├── pairings.rs    # /pairings
│   │   ├── rankings.rs    # /rankings
│   │   ├── events.rs      # /events, /event add, /event remove
│   │   ├── teammates.rs   # /teammates add/remove/list
│   │   └── config.rs      # /set-bcp-token
│   ├── bcp.rs             # BCP API client + serde response types
│   ├── db.rs              # SQLite queries via sqlx
│   └── format.rs          # Discord embed formatting
├── teammates.txt          # Seed data (imported on first run if DB is empty)
└── docs/
```

## Deployment (Railway)

- **Dockerfile:** Multi-stage build. Stage 1: `cargo-chef` for dependency
  caching + release build. Stage 2: slim runtime image (`debian:bookworm-slim`)
  with the binary and migrations.
- **Persistent volume:** Mounted at `/data`, SQLite file at `/data/scd-bot.db`.
- **Environment variables:**
  - `DISCORD_TOKEN` (required) — Discord bot token
  - `DATABASE_URL` (required) — `sqlite:///data/scd-bot.db`
  - `ADMIN_ROLE_ID` (required) — Discord role ID for admin commands
- **Deploy trigger:** Push to main via `jj git push`

## Version Control

- Initialize with `jj git init`
- Branch naming: `wnmitch/<feature>`
- Conventional commits

## Verification

1. `cargo build` — compiles
2. `cargo test` — unit tests for formatting, DB queries, BCP response parsing
3. Run locally with a test Discord server and `.env` file
4. `/events` returns empty list
5. `/teammates add "Test Player"` adds, `/teammates list` shows it
6. `/event add "Test Event" "Ndz0fsRUWdHS" "2026-03-30"` registers event
7. `/pairings` fetches from BCP and filters to teammates
8. `/rankings` fetches standings and formats correctly
9. Deploy to Railway, verify persistent volume survives redeploys
