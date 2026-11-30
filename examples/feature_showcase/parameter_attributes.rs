use poise::serenity_prelude as serenity;

use crate::{Context, Error};

/// Add multiple numbers
///
/// Demonstrates the `#[min]` and `#[max]` input filters.
///
/// Note that while this command will work as a prefix or slash command, the `#[min]` and `#[max]`
/// input filters only work for slash commands.
#[poise::command(prefix_command, slash_command)]
pub async fn addmultiple(
    ctx: Context<'_>,
    #[description = "An operand"] a: i8,
    #[description = "An operand"] b: u64,
    #[description = "An operand"]
    #[min = 1_234_567_890_123_456_i64]
    #[max = 1_234_567_890_987_654_i64]
    c: i64,
) -> Result<(), Error> {
    ctx.say(format!("Result: {}", i128::from(a) + i128::from(b) + i128::from(c))).await?;

    Ok(())
}

/// Display information about a voice channel
///
/// Demonstrates the `#[channel_types]` input filter.
#[poise::command(slash_command)]
pub async fn voiceinfo(
    ctx: Context<'_>,
    #[description = "Information about a server voice channel"]
    #[channel_types("Voice")]
    channel: serenity::GuildChannel,
) -> Result<(), Error> {
    let response = format!(
        "\
**Name**: {}
**Bitrate**: {}
**User limit**: {}
**RTC region**: {}
**Video quality mode**: {:?}",
        channel.base.name,
        channel.bitrate.unwrap_or_default(),
        channel.user_limit.unwrap_or_default(),
        channel.rtc_region.unwrap_or_default(),
        channel.video_quality_mode
    );

    ctx.say(response).await?;
    Ok(())
}

/// Display the content of a text file
///
/// Demonstrates the `#[file_types]` input filter.
#[poise::command(slash_command)]
pub async fn display_text(
    ctx: Context<'_>,
    #[description = "Text file to send as a message"]
    #[file_types(".txt")]
    file: serenity::Attachment,
) -> Result<(), Error> {
    let file = file.download().await?;
    let content = str::from_utf8(file.as_slice())?;
    let response = content.chars().take(2000).collect::<String>();

    ctx.say(response).await?;
    Ok(())
}

/// Parse arguments starting from the end of a string
///
/// Demonstrates the `#[lazy]` parser attribute.
#[poise::command(prefix_command)]
pub async fn reverse(
    ctx: Context<'_>,
    #[lazy] first: Option<String>,
    #[lazy] second: Option<String>,
    third: Option<String>,
) -> Result<(), Error> {
    if let Some(first) = first {
        ctx.say(format!("First: {first}")).await?;
    }
    if let Some(second) = second {
        ctx.say(format!("Second: {second}")).await?;
    }
    if let Some(third) = third {
        ctx.say(format!("Third: {third}")).await?;
    }
    Ok(())
}

/// Echo the provided string
///
/// Demonstrates the `#[rest]` parser attribute.
#[poise::command(prefix_command, slash_command)]
pub async fn say(
    ctx: Context<'_>,
    #[rest]
    #[description = "Text to say"]
    msg: String,
) -> Result<(), Error> {
    ctx.say(msg).await?;
    Ok(())
}

/// Respond if the `flag` argument is provided (prefix) or set to `true` (slash)
///
/// Demonstrates the `#[flag]` parser attribute.
#[poise::command(prefix_command, slash_command)]
pub async fn test_flag(ctx: Context<'_>, #[flag] flag: bool) -> Result<(), Error> {
    if flag {
        ctx.say("Flag was set.").await?;
    }
    Ok(())
}

/// Display the provided `IpAddr`
///
/// Demonstrates the `#[string]` parser attribute.
#[poise::command(prefix_command, slash_command)]
pub async fn test_fromstr(
    ctx: Context<'_>,
    #[string] ip_addr: std::net::IpAddr,
) -> Result<(), Error> {
    ctx.say(format!("{ip_addr:?}")).await?;
    Ok(())
}

#[derive(Debug, poise::ChoiceParameter)]
pub enum PunishType {
    Ban,
    Kick,
    Mute,
}

/// A dummy punishment command
///
/// Demonstrates the `#[rename]` meta property attribute.
#[poise::command(slash_command)]
pub async fn punish(
    ctx: Context<'_>,
    #[description = "Punishment type"]
    #[rename = "type"]
    punish_type: PunishType,
    #[description = "User to execute the punishment on"] user: serenity::User,
) -> Result<(), Error> {
    let text = match punish_type {
        PunishType::Ban => format!("{} has been banned!", user.name),
        PunishType::Kick => format!("{} has been kicked!", user.name),
        PunishType::Mute => format!("{} has been muted!", user.name),
    };
    ctx.say(text).await?;

    Ok(())
}

/// Display a string of 3-5 characters
///
/// Demonstrates the `#[min_length]` and `#[max_length]` input filters (slash only).
#[poise::command(slash_command)]
pub async fn stringlen(
    ctx: Context<'_>,
    #[min_length = 3]
    #[max_length = 5]
    s: String,
) -> Result<(), Error> {
    ctx.say(format!("You wrote: {s}")).await?;
    Ok(())
}
