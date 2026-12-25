#![warn(clippy::pedantic)]

mod commands;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use poise::serenity_prelude as serenity;

// Types used by all command functions.
type Error = Box<dyn std::error::Error + Send + Sync>;
type Context<'a> = poise::Context<'a, Data, Error>;

// Custom user data passed to all command functions.
pub struct Data {
    votes: Mutex<HashMap<String, u32>>,
}

// This is our custom error handler.
async fn on_error(error: poise::FrameworkError<'_, Data, Error>) {
    match error {
        // We match any errors that we want to customize handling for.
        poise::FrameworkError::Command { error, ctx, .. } => {
            println!("Error in command `{}`: {error:?}", ctx.command().name);
        },
        // And we forward the rest to the default handler.
        error => {
            if let Err(e) = poise::builtins::on_error(error).await {
                println!("Error while handling error: {e}");
            }
        },
    }
}

// Slash commands will not be available in the client until you register them; using a prefix
// command is the recommended method for doing so. This is possible without the `MESSAGE_CONTENT`
// intent if you enable `PrefixFrameworkOptions::mention_as_prefix`.
#[poise::command(prefix_command, owners_only)]
async fn register_commands(ctx: Context<'_>) -> Result<(), Error> {
    let commands = &ctx.framework().options().commands;
    // This registers commands globally, meaning for all guilds/contexts. To register for a single
    // guild only, use `builtins::register_in_guild`.
    poise::builtins::register_globally(ctx.http(), commands).await?;

    ctx.say("Successfully registered slash commands!").await?;
    Ok(())
}

#[tokio::main]
async fn main() {
    // Installs a global tracing subscriber to format and log `tracing` data from Poise.
    // By default, this will emit all events `INFO` level and above. You can change this by
    // setting the `RUST_LOG` environmental variable.
    tracing_subscriber::fmt::init();

    // `FrameworkOptions` contains all of Poise's configuration options in a single struct.
    // The struct implements `Default`, making all fields optional.
    let options = poise::FrameworkOptions {
        commands: vec![register_commands(), commands::vote(), commands::getvotes()],
        prefix_options: poise::PrefixFrameworkOptions {
            // Set the main prefix.
            prefix: Some("~".into()),
            // Set any additional prefixes.
            additional_prefixes: vec![
                poise::Prefix::Literal("hey bot,"),
                poise::Prefix::Literal("hey bot"),
            ],
            // Set an edit tracker, which is needed for edit tracking features in prefix commands.
            edit_tracker: Some(Arc::new(poise::EditTracker::for_timespan(Duration::from_hours(1)))),
            // You can also enable `mention_as_prefix` to use a bot mention as a prefix.
            // mention_as_prefix: true,
            ..Default::default()
        },
        // The global error handler for all error cases that may occur.
        on_error: |error| Box::pin(on_error(error)),
        // This code is run before every command.
        pre_command: |ctx| {
            Box::pin(async move {
                println!("Executing command {}...", ctx.command().qualified_name);
            })
        },
        // This code is run after a command if it was successful (returned `Ok`).
        post_command: |ctx| {
            Box::pin(async move {
                println!("Executed command {}!", ctx.command().qualified_name);
            })
        },
        // Every command invocation must pass this check to continue execution.
        command_check: Some(|ctx| Box::pin(async move { Ok(ctx.author().id != 123_456_789) })),
        // When this is `false` (the default value), command checks are enforced even for owners.
        // Set to `true` to bypass checks for owners, which can be useful for testing.
        skip_checks_for_owners: false,
        ..Default::default()
    };

    let token = serenity::Token::from_env("DISCORD_TOKEN").unwrap();
    // The `MESSAGE_CONTENT` intent is required to use prefix commands without a mention. This is
    // a privileged intent and must also be enabled in the Discord Developer Portal.
    let intents =
        serenity::GatewayIntents::non_privileged() | serenity::GatewayIntents::MESSAGE_CONTENT;

    let client = serenity::ClientBuilder::new(token, intents)
        .framework(Box::new(poise::Framework::new(options)))
        // Set up a Serenity `EventHandler` here if you wish to handle non-command events.
        // .event_handler(Arc::new(EventHandler))
        .data::<Data>(Arc::new(Data {
            votes: Mutex::new(HashMap::new()),
        }))
        .await;

    client.unwrap().start().await.unwrap();
}
