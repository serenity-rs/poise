//! Poise supports several pre-command checks (sorted by order of execution):
//! - `owners_only`
//! - `required_permissions`
//! - `required_bot_permissions`
//! - global check function
//! - command-specific check function
//! - cooldowns
use poise::serenity_prelude as serenity;

use crate::{Context, Error};

/// Shut it all down!
///
/// Demonstrates the `owners_only` check. Restricts command use to the app owner by default;
/// other users can be added via `FrameworkOptions::owners`.
#[poise::command(prefix_command, owners_only, hide_in_help)]
pub async fn shutdown(ctx: Context<'_>) -> Result<(), Error> {
    ctx.serenity_context().shutdown_all();
    Ok(())
}

/// A moderator-only command
///
/// Demonstrates the `required_permissions` check. This permissions check is enforced by Poise.
/// For a check enforced server-side, use `default_member_permissions`.
#[poise::command(
    prefix_command,
    slash_command,
    // Multiple permissions can be OR-ed together with `|` to make them all required.
    required_permissions = "MANAGE_MESSAGES | MANAGE_THREADS",
)]
pub async fn modonly(ctx: Context<'_>) -> Result<(), Error> {
    ctx.say("You are a mod because you were able to invoke this command.").await?;
    Ok(())
}

/// Delete a message
///
/// Demonstrates the `required_bot_permissions` check.
#[poise::command(prefix_command, slash_command, required_bot_permissions = "MANAGE_MESSAGES")]
pub async fn delete(
    ctx: Context<'_>,
    #[description = "Message to be deleted"] msg: serenity::Message,
    reason: Option<String>,
) -> Result<(), Error> {
    msg.delete(ctx.http(), reason.as_deref()).await?;
    Ok(())
}

// A command check callback function that returns true if username is Ferris.
async fn is_ferris(ctx: Context<'_>) -> Result<bool, Error> {
    let nickname = match ctx.guild_id() {
        Some(guild_id) => ctx.author().nick_in(ctx, guild_id).await,
        None => None,
    };
    let name = nickname.as_deref().unwrap_or(&ctx.author().name);

    Ok(name.eq_ignore_ascii_case("ferris"))
}

// A command check callback function that always passes and prints a line on the console.
async fn noisy_check(_ctx: Context<'_>) -> Result<bool, Error> {
    println!("Noisy check has been called!");
    Ok(true)
}

/// Crab party... only for "Ferris"!
///
/// Demonstrates the use of command checks.
#[poise::command(
    prefix_command,
    slash_command,
    check = "is_ferris",
    // You can write `check = ...` multiple times to add multiple checks.
    check = "noisy_check",
)]
pub async fn ferrisparty(ctx: Context<'_>) -> Result<(), Error> {
    let response = "```\n".to_owned()
        + &r"    _~^~^~_
\) /  o o  \ (/
  '_   ¬   _'
  | '-----' |
"
        .repeat(3)
        + "```";
    ctx.say(response).await?;
    Ok(())
}

/// Add two numbers
///
/// Demonstrates the use of various cooldowns.
#[poise::command(
    prefix_command,
    track_edits,
    slash_command,
    // All cooldowns provided in seconds.
    global_cooldown = 1,
    user_cooldown = 5,
    guild_cooldown = 2,
    channel_cooldown = 2,
    member_cooldown = 3,
)]
pub async fn cooldowns(ctx: Context<'_>) -> Result<(), Error> {
    ctx.say("You successfully called the command.").await?;
    Ok(())
}

/// Get the guild name
///
/// Demonstrates the `guild-only` check.
#[poise::command(prefix_command, slash_command, guild_only)]
pub async fn get_guild_name(ctx: Context<'_>) -> Result<(), Error> {
    ctx.say(format!("The name of this guild is: {}", ctx.partial_guild().await.unwrap().name))
        .await?;

    Ok(())
}

/// A DM-only command
///
/// Demonstrates the `dm_only` check.
#[poise::command(prefix_command, slash_command, dm_only)]
pub async fn only_in_dms(ctx: Context<'_>) -> Result<(), Error> {
    ctx.say("This is a DM channel.").await?;

    Ok(())
}

/// A very saucy command
///
/// Demonstrates the `nsfw_only` check.
#[poise::command(prefix_command, slash_command, nsfw_only)]
pub async fn lennyface(ctx: Context<'_>) -> Result<(), Error> {
    ctx.say("( ͡° ͜ʖ ͡°)").await?;

    Ok(())
}

/// For admins only!
///
/// Demonstrates the `default_member_permissions` check. This is enforced server-side and can
/// also be modified server-side, e.g., by the server admin.
#[poise::command(slash_command, default_member_permissions = "ADMINISTRATOR")]
pub async fn permissions_v2(ctx: Context<'_>) -> Result<(), Error> {
    ctx.say("Whoop! You're authorized!").await?;

    Ok(())
}
