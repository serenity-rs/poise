use poise::serenity_prelude as serenity;

use crate::{Context, Error};

/// Query information about a user
///
/// Demonstrates a User context menu command.
#[poise::command(context_menu_command = "User information", slash_command)]
pub async fn user_info(
    ctx: Context<'_>,
    #[description = "User to query information about"] user: serenity::User,
) -> Result<(), Error> {
    let response = format!("**Name**: {}\n**Created**: {}", user.name, user.id.created_at());

    ctx.say(response).await?;
    Ok(())
}

/// Echo the content of a message
///
/// Demonstrates a Message context menu command.
#[poise::command(context_menu_command = "Echo", slash_command)]
pub async fn echo(
    ctx: Context<'_>,
    #[description = "Message to echo (enter a link or ID)"] msg: serenity::Message,
) -> Result<(), Error> {
    ctx.say(msg.content).await?;
    Ok(())
}
