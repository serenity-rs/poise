use crate::{Context, Error};

/// Say hello
///
/// Demonstrates how to respond to an interaction using `Context::reply`.
#[poise::command(slash_command, prefix_command)]
pub async fn reply(ctx: Context<'_>) -> Result<(), Error> {
    ctx.reply(format!("Hello {}!", ctx.author().name)).await?;
    Ok(())
}
