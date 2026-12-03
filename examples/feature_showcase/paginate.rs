use crate::{Context, Error};

/// A simple pagination command
///
/// Demonstrates the `paginate` builtin.
#[poise::command(slash_command, prefix_command)]
pub async fn paginate(ctx: Context<'_>) -> Result<(), Error> {
    let pages = &[
        "Content of first page",
        "Content of second page",
        "Content of third page",
        "Content of fourth page",
    ];

    poise::builtins::paginate(ctx, pages).await?;

    Ok(())
}
