//! Poise supports both guild/server and user installation contexts, as well as all three
//! interaction contexts: guild, bot DM, and private channel.
//!
//! `install_context` determines how the bot has to be installed for a command to be available,
//! and `interaction_context` determines where a command can be used. The commands below show how
//! to combine these settings for various use cases.
use poise::serenity_prelude as serenity;

use crate::{Context, Error};

/// Available everywhere (slash command)
#[poise::command(
    slash_command,
    install_context = "Guild|User",
    interaction_context = "Guild|BotDm|PrivateChannel"
)]
pub async fn everywhere(ctx: Context<'_>) -> Result<(), Error> {
    ctx.say("This command is available everywhere!").await?;
    Ok(())
}

/// Available everywhere (context menu command)
#[poise::command(
    context_menu_command = "Everywhere",
    install_context = "Guild|User",
    interaction_context = "Guild|BotDm|PrivateChannel"
)]
pub async fn everywhere_context(ctx: Context<'_>, msg: serenity::Message) -> Result<(), Error> {
    msg.reply(ctx.http(), "This context menu command is available everywhere!").await?;
    Ok(())
}

/// Available with a user install only
#[poise::command(
    slash_command,
    install_context = "User",
    interaction_context = "Guild|BotDm|PrivateChannel"
)]
pub async fn user_install(ctx: Context<'_>) -> Result<(), Error> {
    ctx.say("This command is available only with a user install!").await?;
    Ok(())
}

/// Not available in guilds
#[poise::command(
    slash_command,
    install_context = "User",
    interaction_context = "BotDm|PrivateChannel"
)]
pub async fn not_in_guilds(ctx: Context<'_>) -> Result<(), Error> {
    ctx.say("This command is not available in guilds!").await?;
    Ok(())
}

/// User install only in guilds
#[poise::command(slash_command, install_context = "User", interaction_context = "Guild")]
pub async fn user_install_guild(ctx: Context<'_>) -> Result<(), Error> {
    ctx.say("This command is available in guilds only with a user install!").await?;
    Ok(())
}
