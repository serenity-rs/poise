//! `poise::Framework` normally takes care of client creation and event handling for you. This
//! example shows how to handle these on your own and simply forward events you receive to poise.
//!
//! Note: This example does not set a custom prefix; mention the bot as a prefix instead.
#![warn(clippy::pedantic)]
#![expect(clippy::single_match)]

use std::sync::Arc;

use poise::serenity_prelude as serenity;

type Error = serenity::Error;

#[poise::command(prefix_command)]
async fn ping(ctx: poise::Context<'_, (), Error>) -> Result<(), Error> {
    ctx.say("Pong!").await?;
    Ok(())
}

struct Handler {
    options: poise::FrameworkOptions<(), Error>,
}

#[serenity::async_trait]
impl serenity::EventHandler for Handler {
    async fn dispatch(&self, serenity_context: &serenity::Context, event: &serenity::FullEvent) {
        match event {
            serenity::FullEvent::Message { new_message, .. } => {
                // `FrameworkContext` contains all data that `poise::Framework` normally manages.
                let framework_data = poise::FrameworkContext {
                    serenity_context,
                    options: &self.options,
                };

                let invocation_data = tokio::sync::Mutex::new(Box::new(()) as _);
                let trigger = poise::MessageDispatchTrigger::MessageCreate;
                let mut parent_commands = Vec::new();

                let res = poise::dispatch_message(
                    framework_data,
                    new_message,
                    trigger,
                    &invocation_data,
                    &mut parent_commands,
                );

                if let Err(err) = res.await {
                    err.handle(&self.options).await;
                }
            },
            // For slash commands to work, forward `InteractionCreate`. For edit tracking, forward
            // `MessageUpdate`.
            _ => {},
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    let token = serenity::Token::from_env("DISCORD_TOKEN")?;
    let intents = serenity::GatewayIntents::non_privileged();
    let mut handler = Handler {
        options: poise::FrameworkOptions {
            commands: vec![ping()],
            prefix_options: poise::PrefixFrameworkOptions {
                mention_as_prefix: true,
                ..Default::default()
            },
            ..Default::default()
        },
    };
    poise::set_qualified_names(&mut handler.options.commands); // Some setup.

    let mut client =
        serenity::Client::builder(token, intents).event_handler(Arc::new(handler)).await?;

    client.start().await?;

    Ok(())
}
