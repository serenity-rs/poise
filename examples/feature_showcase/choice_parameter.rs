use crate::{Context, Error};

#[derive(Debug, poise::ChoiceParameter)]
pub enum MyStringChoice {
    #[name = "The first choice"]
    A,
    #[name = "The second choice"]
    #[name = "A single choice can have multiple names"]
    B,
    // If no name is given, the variant name is used.
    C,
}

/// Make a choice
///
/// Demonstrates the use of the `ChoiceParameter` derive macro.
#[poise::command(prefix_command, slash_command)]
pub async fn choice(
    ctx: Context<'_>,
    #[description = "The choice you want to choose"] choice: MyStringChoice,
) -> Result<(), Error> {
    ctx.say(format!("You entered {choice:?}")).await?;
    Ok(())
}

// For simple choices, you can also declare the options inline.
//
// Features: Supports duplicate options and theoretically any type that implements `Display`.
//
// Limitations: Due to macro limitations (partially self-imposed, partially external), inline
// choices currently do not support `Option` parameters, and only support parameter types that can
// be constructed from a literal which can be converted to a string at compile time.

/// Choose a continent
///
/// Demonstrates the use of the `#[choices]` attribute to define string choices inline.
#[poise::command(slash_command)]
pub async fn inline_choice(
    ctx: Context<'_>,
    #[description = "Which continent are you from"]
    #[choices("Europe", "Asia", "Africa", "America", "Australia", "Antarctica")]
    continent: &'static str,
) -> Result<(), Error> {
    ctx.say(format!("{continent} is a great continent!")).await?;
    Ok(())
}

/// Choose a number
///
/// Demonstrates the use of the `#[choices]` attribute to define integer choices inline.
#[poise::command(slash_command)]
pub async fn inline_choice_int(
    ctx: Context<'_>,
    #[description = "Choose a number"]
    #[choices(1, 2, 3, 4, 5, 4, 3, 2, 1)]
    number: Option<u32>,
) -> Result<(), Error> {
    if let Some(number) = number {
        ctx.say(format!("You chose {number}... for better or for worse.")).await?;
    }
    Ok(())
}
