use poise::serenity_prelude as serenity;

use crate::{Context, Error};

/// Add two numbers
///
/// Demonstrates Poise's edit tracking functionality for prefix commands.
#[poise::command(prefix_command, track_edits, slash_command)]
pub async fn add(
    ctx: Context<'_>,
    #[description = "First operand"] a: f64,
    #[description = "Second operand"] b: f32,
) -> Result<(), Error> {
    ctx.say(format!("Result: {}", a + f64::from(b))).await?;

    Ok(())
}

/// Test reuse of an initial response
///
/// Demonstrates Poise's `reuse_response` feature, which edits the initial response instead of
/// sending a new message. This is implied by `track_edits` but can also be used separately as long
/// as `PrefixFrameworkOptions::edit_tracker` is set.
#[poise::command(slash_command, prefix_command, reuse_response)]
pub async fn test_reuse_response(ctx: Context<'_>) -> Result<(), Error> {
    // Create the initial response.
    let image_url = "https://raw.githubusercontent.com/serenity-rs/serenity/current/logo.png";
    let embed = serenity::CreateEmbed::default()
        .description("embed 1")
        .image(image_url, Some("Serenity logo".into()));
    let buttons =
        [serenity::CreateButton::new("1").label("button 1").style(serenity::ButtonStyle::Primary)];
    let components =
        [serenity::CreateComponent::ActionRow(serenity::CreateActionRow::buttons(&buttons))];
    let reply =
        poise::CreateReply::default().content("message 1").embed(embed).components(&components);

    // Send the initial response.
    ctx.send(reply).await?;

    tokio::time::sleep(std::time::Duration::from_secs(2)).await;

    // Create the second response.
    let image_url = "https://raw.githubusercontent.com/serenity-rs/serenity/current/examples/e09_create_message_builder/ferris_eyes.png";
    let embed = serenity::CreateEmbed::default()
        .description("embed 2")
        .image(image_url, Some("Ferris with big eyes".into()));
    let buttons =
        [serenity::CreateButton::new("2").label("button 2").style(serenity::ButtonStyle::Danger)];
    let components =
        [serenity::CreateComponent::ActionRow(serenity::CreateActionRow::buttons(&buttons))];
    let reply =
        poise::CreateReply::default().content("message 2").embed(embed).components(&components);

    // This edits the initial response since we are using `reuse_response`.
    ctx.send(reply).await?;
    Ok(())
}
