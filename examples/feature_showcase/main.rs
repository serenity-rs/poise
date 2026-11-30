#![warn(clippy::pedantic)]
#![allow(clippy::unused_async)]

mod attachment_parameter;
mod autocomplete;
mod bool_parameter;
mod builtins;
mod checks;
mod choice_parameter;
mod code_block_parameter;
mod collector;
mod context_menu;
mod inherit_checks;
mod localization;
mod modal;
mod paginate;
mod panic_handler;
mod parameter_attributes;
mod raw_identifiers;
mod response_with_reply;
mod subcommand_required;
mod subcommands;
mod track_edits;
mod user_apps;

use std::sync::Arc;
use std::time::Duration;

use poise::serenity_prelude as serenity;

type Error = Box<dyn std::error::Error + Send + Sync>;
type Context<'a> = poise::Context<'a, Data, Error>;
type Data = ();

#[poise::command(prefix_command, owners_only)]
async fn register_commands(ctx: Context<'_>) -> Result<(), Error> {
    let commands = &ctx.framework().options().commands;
    poise::builtins::register_globally(ctx.http(), commands).await?;

    ctx.say("Successfully registered slash commands!").await?;
    Ok(())
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let framework_options = poise::FrameworkOptions {
        commands: vec![
            register_commands(),
            attachment_parameter::file_details(),
            attachment_parameter::totalsize(),
            autocomplete::greet(),
            bool_parameter::oracle(),
            #[cfg(feature = "cache")]
            builtins::servers(),
            checks::shutdown(),
            checks::modonly(),
            checks::delete(),
            checks::ferrisparty(),
            checks::cooldowns(),
            checks::get_guild_name(),
            checks::only_in_dms(),
            checks::lennyface(),
            checks::permissions_v2(),
            choice_parameter::choice(),
            choice_parameter::inline_choice(),
            choice_parameter::inline_choice_int(),
            code_block_parameter::code(),
            collector::boop(),
            context_menu::user_info(),
            context_menu::echo(),
            inherit_checks::parent_checks(),
            localization::welcome(),
            modal::modal(),
            modal::modal_with_defaults(),
            modal::component_modal(),
            paginate::paginate(),
            panic_handler::div(),
            parameter_attributes::addmultiple(),
            parameter_attributes::voiceinfo(),
            parameter_attributes::display_text(),
            parameter_attributes::reverse(),
            parameter_attributes::say(),
            parameter_attributes::test_flag(),
            parameter_attributes::test_fromstr(),
            parameter_attributes::punish(),
            parameter_attributes::stringlen(),
            raw_identifiers::r#move(),
            response_with_reply::reply(),
            subcommands::parent(),
            subcommand_required::parent_subcommand_required(),
            track_edits::add(),
            track_edits::test_reuse_response(),
            user_apps::everywhere(),
            user_apps::everywhere_context(),
            user_apps::user_install(),
            user_apps::not_in_guilds(),
            user_apps::user_install_guild(),
        ],
        prefix_options: poise::PrefixFrameworkOptions {
            prefix: Some("~".into()),
            edit_tracker: Some(Arc::new(poise::EditTracker::for_timespan(Duration::from_hours(1)))),
            non_command_message: Some(|_, msg| {
                Box::pin(async move {
                    println!("non command message!: {}", msg.content);
                    Ok(())
                })
            }),
            ..Default::default()
        },
        on_error: |error| {
            Box::pin(async move {
                match error {
                    poise::FrameworkError::ArgumentParse { error, .. } => {
                        println!("Parse error: {error:?}");
                    },
                    other => poise::builtins::on_error(other).await.unwrap(),
                }
            })
        },
        ..Default::default()
    };

    let token = serenity::Token::from_env("DISCORD_TOKEN").unwrap();
    let intents =
        serenity::GatewayIntents::non_privileged() | serenity::GatewayIntents::MESSAGE_CONTENT;

    let client = serenity::ClientBuilder::new(token, intents)
        .framework(Box::new(poise::Framework::new(framework_options)))
        .await;

    client.unwrap().start().await.unwrap();
}
