use crate::{Context, Error};

/// A mysterious command
///
/// Demonstrates how to use Rust keywords as function or parameter names by using raw identifiers.
#[poise::command(prefix_command, slash_command)]
pub async fn r#move(ctx: Context<'_>, r#loop: String, r#fn: String) -> Result<(), Error> {
    ctx.say(format!("called with loop={loop} and fn={fn}")).await?;
    Ok(())
}
