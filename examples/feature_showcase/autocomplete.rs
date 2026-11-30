//! Poise supports autocomplete on slash command parameters. You need to provide an autocomplete
//! function, which will be called on-demand when the user is typing a command.
//!
//! The first parameter of that function should be `ApplicationContext` or `Context`, and the
//! second parameter is a `&str` of the partial input the user has typed so far.
//!
//! As the return value of autocomplete functions, you must return
//! `serenity::CreateAutocompleteResponse`.
use std::fmt::Write as _;

use poise::serenity_prelude as serenity;

use crate::{Context, Error};

// An autocomplete callback function for a string parameter.
async fn autocomplete_name<'a>(
    _ctx: Context<'a>,
    partial: &'a str,
) -> serenity::CreateAutocompleteResponse<'a> {
    // Dummy choices.
    let choices: Vec<_> = ["Amanda", "Bob", "Christian", "Danny", "Ester", "Falk"]
        .into_iter()
        .filter(move |name| name.starts_with(partial))
        .map(serenity::AutocompleteChoice::from)
        .collect();

    serenity::CreateAutocompleteResponse::new().set_choices(choices)
}

// An autocomplete callback function for a number parameter.
async fn autocomplete_number<'a>(
    _ctx: Context<'a>,
    _partial: &'a str,
) -> serenity::CreateAutocompleteResponse<'a> {
    // Dummy choices.
    let choices = [1_u64, 2, 3, 4, 5].iter().map(|&n| {
        serenity::AutocompleteChoice::new(
            format!("{n} (why did discord even give autocomplete choices separate labels)"),
            n,
        )
    });

    serenity::CreateAutocompleteResponse::new().set_choices(choices.collect::<Vec<_>>())
}

/// Greet a user
///
/// Demonstrates autocomplete functionality.
#[poise::command(slash_command)]
pub async fn greet(
    ctx: Context<'_>,
    #[description = "Who to greet"]
    #[autocomplete = "autocomplete_name"]
    name: String,
    #[description = "A lucky number"]
    #[autocomplete = "autocomplete_number"]
    number: Option<u32>,
) -> Result<(), Error> {
    let mut response = format!("Hello {name}");
    if let Some(number) = number {
        let _ = write!(response, ". Today's lucky number is {number}");
    }
    response += "!";

    ctx.say(response).await?;
    Ok(())
}
