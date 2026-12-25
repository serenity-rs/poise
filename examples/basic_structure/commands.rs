use std::fmt::Write as _;

use crate::{Context, Error};

/// Vote for something
///
/// Enter `~vote pumpkin` to vote for pumpkins.
#[poise::command(prefix_command, slash_command)]
pub async fn vote(
    ctx: Context<'_>,
    #[description = "What to vote for"] choice: String,
) -> Result<(), Error> {
    let data = ctx.data();

    // Lock the Mutex inside a block {} to avoid holding the lock across an await point.
    let num_votes = {
        let mut hash_map = data.votes.lock().unwrap();
        let num_votes = hash_map.entry(choice.clone()).or_default();
        *num_votes += 1;
        *num_votes
    };

    let response =
        format!("Successfully voted for {choice}. {choice} now has {num_votes} vote(s)!");
    ctx.say(response).await?;
    Ok(())
}

/// Retrieve number of votes
///
/// Retrieve the number of votes, either in general or for a specific choice:
/// ```
/// ~getvotes
/// ~getvotes pumpkin
/// ```
#[poise::command(prefix_command, track_edits, aliases("votes"), slash_command)]
pub async fn getvotes(
    ctx: Context<'_>,
    #[description = "Choice to retrieve votes for"] choice: Option<String>,
) -> Result<(), Error> {
    if let Some(choice) = choice {
        let num_votes = *ctx.data().votes.lock().unwrap().get(&choice).unwrap_or(&0);
        let response = match num_votes {
            0 => format!("Nobody has voted for {choice} yet."),
            _ => format!("{choice} has received {num_votes} vote(s)."),
        };
        ctx.say(response).await?;
    } else {
        let mut response = String::new();
        for (choice, num_votes) in ctx.data().votes.lock().unwrap().iter() {
            writeln!(response, "{choice}: {num_votes} vote(s)")?;
        }

        if response.is_empty() {
            response += "Nobody has voted for anything yet :(";
        }

        ctx.say(response).await?;
    }

    Ok(())
}
