use crate::{Context, Error};

/// Display the provded key-value args and code block
///
/// Demonstrates the use of `KeyValueArgs` and `CodeBlock` parameters.
#[poise::command(prefix_command)]
pub async fn code(
    ctx: Context<'_>,
    args: poise::KeyValueArgs,
    code: poise::CodeBlock,
) -> Result<(), Error> {
    ctx.say(format!("Key value args: {args:?}\nCode: {code}")).await?;
    Ok(())
}
