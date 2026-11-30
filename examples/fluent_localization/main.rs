#![warn(clippy::pedantic)]

mod translation;

use std::sync::Arc;

use poise::serenity_prelude as serenity;
use translation::tr;

pub struct Data {
    translations: &'static translation::Translations,
}

type Error = Box<dyn std::error::Error + Send + Sync>;
type Context<'a> = poise::Context<'a, Data, Error>;

#[derive(poise::ChoiceParameter)]
pub enum WelcomeChoice {
    Ask,
    GoodPerson,
    Controller,
    Coffee,
}

#[poise::command(slash_command)]
pub async fn welcome(
    ctx: Context<'_>,
    user: serenity::User,
    message: WelcomeChoice,
) -> Result<(), Error> {
    use poise::ChoiceParameter as _;

    ctx.say(format!("{user} {}", tr!(ctx, message.name()))).await?;
    Ok(())
}

#[poise::command(slash_command)]
pub async fn info(ctx: Context<'_>) -> Result<(), Error> {
    let guild = ctx.partial_guild().await.ok_or_else(|| tr!(ctx, "not-in-guild-error"))?;

    let response = tr!(ctx, "guild-info",
        name: &*guild.name,
        emojiCount: guild.emojis.len(),
        emojis: guild.emojis.iter().map(ToString::to_string).collect::<String>(),
        roleCount: guild.roles.len(),
        stickerCount: guild.stickers.len(),
    );

    ctx.say(response).await?;
    Ok(())
}

#[poise::command(prefix_command)]
async fn register(ctx: Context<'_>) -> Result<(), Error> {
    poise::builtins::register_application_commands_buttons(ctx).await?;
    Ok(())
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let mut commands = vec![welcome(), info(), register()];
    let translations = translation::read_ftl().expect("failed to read translation files");

    // We leak the translations so we can easily copy around `&'static str`s, to the downside
    // that the OS will reclaim the memory at the end of `main` instead of the Drop implementation.
    let translations: &'static translation::Translations = Box::leak(Box::new(translations));

    translation::apply_translations(translations, &mut commands);

    let token = serenity::Token::from_env("DISCORD_TOKEN").unwrap();
    let intents = serenity::GatewayIntents::non_privileged();

    let options = poise::FrameworkOptions {
        commands,
        prefix_options: poise::PrefixFrameworkOptions {
            mention_as_prefix: true,
            ..Default::default()
        },
        ..Default::default()
    };

    let client = serenity::ClientBuilder::new(token, intents)
        .data::<Data>(Arc::new(Data { translations }))
        .framework(Box::new(poise::Framework::new(options)))
        .await;

    client.unwrap().start().await.unwrap();
}
