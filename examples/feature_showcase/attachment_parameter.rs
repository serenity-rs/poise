use poise::serenity_prelude as serenity;

use crate::{Context, Error};

/// View the difference between two file sizes
///
/// Demonstrates the use of required and optional `Attachment` parameters.
#[poise::command(prefix_command, slash_command)]
pub async fn file_details(
    ctx: Context<'_>,
    #[description = "File to examine"] file: serenity::Attachment,
    #[description = "Second file to examine"] file_2: Option<serenity::Attachment>,
) -> Result<(), Error> {
    ctx.say(format!(
        "First file name: **{}**. File size difference: **{}** bytes.",
        file.filename,
        file.size.abs_diff(file_2.map_or(0, |f| f.size))
    ))
    .await?;
    Ok(())
}

/// View the total size of one or more files
///
/// Demonstrates the use of a `Vec<Attachment>` parameter.
#[poise::command(prefix_command)]
pub async fn totalsize(
    ctx: Context<'_>,
    #[description = "Files to examine"] files: Vec<serenity::Attachment>,
) -> Result<(), Error> {
    let total = files.iter().map(|f| u64::from(f.size)).sum::<u64>();

    ctx.say(format!(
        "Total file size: `{total}B`. Average size: `{}B`.",
        total.checked_div(files.len() as _).unwrap_or(0)
    ))
    .await?;

    Ok(())
}
