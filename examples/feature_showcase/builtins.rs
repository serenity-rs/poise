use crate::{Context, Error};

/// List the bot's servers with member counts
///
/// Demonstrates the `servers` builtin.
#[cfg(feature = "cache")]
#[poise::command(slash_command, prefix_command)]
pub async fn servers(ctx: Context<'_>) -> Result<(), Error> {
    poise::builtins::servers(ctx).await?;
    Ok(())
}
