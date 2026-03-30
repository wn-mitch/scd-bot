pub mod bcp;
pub mod commands;
pub mod db;
pub mod format;

use poise::serenity_prelude as serenity;

pub struct Data {
    pub pool: sqlx::SqlitePool,
    pub bcp: bcp::BcpClient,
    pub admin_role_id: serenity::RoleId,
}

pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Context<'a> = poise::Context<'a, Data, Error>;

pub async fn is_admin(ctx: Context<'_>) -> Result<bool, Error> {
    let admin_role = ctx.data().admin_role_id;
    if let Some(member) = ctx.author_member().await {
        if member.roles.contains(&admin_role) {
            return Ok(true);
        }
    }
    if let Some(guild) = ctx.guild() {
        if guild.owner_id == ctx.author().id {
            return Ok(true);
        }
    }
    Ok(false)
}
