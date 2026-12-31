use crate::{Context, Error};

/// Visit the oracle
///
/// Demonstrates the use of a `bool` parameter.
#[poise::command(slash_command, prefix_command)]
pub async fn oracle(
    ctx: Context<'_>,
    #[description = "Make a decision"] b: bool,
) -> Result<(), Error> {
    if b {
        ctx.say("You seem to be an optimistic kind of person...").await?;
    } else {
        ctx.say("You seem to be a pessimistic kind of person...").await?;
    }
    Ok(())
}
