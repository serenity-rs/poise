use crate::{Context, Error};

/// A command that panics when dividing by zero
///
/// Demonstrates the ability of Poise's panic handler to catch panics.
#[poise::command(slash_command, prefix_command)]
pub async fn div(ctx: Context<'_>, a: i32, b: i32) -> Result<(), Error> {
    ctx.say((a / b).to_string()).await?;
    Ok(())
}
