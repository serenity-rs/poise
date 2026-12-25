use poise::{CreateReply, serenity_prelude as serenity};

use crate::{Context, Error};

/// Boop the bot!
///
/// Demonstrates the use of collectors.
#[poise::command(prefix_command, track_edits, slash_command)]
pub async fn boop(ctx: Context<'_>) -> Result<(), Error> {
    let uuid_boop = ctx.id();

    let buttons = [serenity::CreateButton::new(format!("{uuid_boop}"))
        .style(serenity::ButtonStyle::Primary)
        .label("Boop me!")];

    let components =
        [serenity::CreateComponent::ActionRow(serenity::CreateActionRow::buttons(&buttons))];
    let reply = CreateReply::default().content("I want some boops!").components(&components);

    ctx.send(reply).await?;

    let mut boop_count = 0;
    // We filter by author ID, channel ID, and custom ID, so all other interactions are ignored.
    // Collects valid interactions for two minutes (our timeout).
    while let Some(mci) = serenity::ComponentInteractionCollector::new(ctx.serenity_context())
        .author_id(ctx.author().id)
        .channel_id(ctx.channel_id())
        .timeout(std::time::Duration::from_mins(2))
        .filter(move |mci| mci.data.custom_id.as_str() == uuid_boop.to_string())
        .await
    {
        boop_count += 1;

        let mut msg = mci.message.clone();
        msg.edit(ctx, serenity::EditMessage::new().content(format!("Boop count: {boop_count}")))
            .await?;

        // Send an `Acknowledge` response to prevent users from seeing a failed interaction error.
        mci.create_response(ctx.http(), serenity::CreateInteractionResponse::Acknowledge).await?;
    }

    Ok(())
}
