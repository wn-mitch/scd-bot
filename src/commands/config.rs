use crate::{is_admin, Context, Error};

/// Set the BCP API bearer token
#[poise::command(slash_command, check = "is_admin", rename = "set-bcp-token")]
pub async fn set_bcp_token(
    ctx: Context<'_>,
    #[description = "BCP bearer token from browser devtools"] token: String,
) -> Result<(), Error> {
    let pool = &ctx.data().pool;
    crate::db::set_config(pool, "bcp_token", &token).await?;
    let reply = poise::CreateReply::default()
        .content("BCP token updated.")
        .ephemeral(true);
    ctx.send(reply).await?;
    Ok(())
}
