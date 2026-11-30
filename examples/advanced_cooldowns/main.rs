#![warn(clippy::pedantic)]

use poise::serenity_prelude as serenity;

type Data = (); // User data, which is stored and accessible in all command invocations.
type Error = Box<dyn std::error::Error + Send + Sync>;
type Context<'a> = poise::Context<'a, Data, Error>;

#[poise::command(slash_command, prefix_command)]
async fn dynamic_cooldowns(ctx: Context<'_>) -> Result<(), Error> {
    {
        let mut cooldown_tracker = ctx.command().cooldowns.lock().unwrap();

        // You can change the cooldown duration depending on the message author, for example.
        let mut cooldown_durations = poise::CooldownConfig::default();
        if ctx.author().id == 472_029_906_943_868_929 {
            cooldown_durations.user = Some(std::time::Duration::from_secs(10));
        }

        match cooldown_tracker.remaining_cooldown(ctx.cooldown_context(), &cooldown_durations) {
            Some(remaining) => {
                return Err(format!("Please wait {} seconds", remaining.as_secs()).into());
            },
            None => cooldown_tracker.start_cooldown(ctx.cooldown_context()),
        }
    };

    ctx.say("You successfully invoked the command!").await?;
    Ok(())
}

#[poise::command(prefix_command, owners_only)]
async fn register_commands(ctx: Context<'_>) -> Result<(), Error> {
    let commands = &ctx.framework().options().commands;
    poise::builtins::register_globally(ctx.http(), commands).await?;

    ctx.say("Successfully registered slash commands!").await?;
    Ok(())
}

#[tokio::main]
async fn main() {
    let token = serenity::Token::from_env("DISCORD_TOKEN").unwrap();
    let intents = serenity::GatewayIntents::non_privileged();

    let options = poise::FrameworkOptions {
        commands: vec![register_commands(), dynamic_cooldowns()],
        // This is important! If left unset, `manual_cooldowns` will default to `false` and the
        // command will be marked as invoked before our custom cooldown code has run, even if the
        // command ends up not running!
        manual_cooldowns: true,
        prefix_options: poise::PrefixFrameworkOptions {
            mention_as_prefix: true,
            ..Default::default()
        },
        ..Default::default()
    };

    let client = serenity::Client::builder(token, intents)
        .framework(Box::new(poise::Framework::new(options)))
        .await;

    client.unwrap().start().await.unwrap();
}
