use crate::{Context, Error};
use poise::serenity_prelude::User;
use poise::command;

/// Check your balance
#[command(slash_command, prefix_command, aliases("bal"))]
pub async fn balance(
    ctx: Context<'_>,
    #[description = "Selected user"] user: Option<User>,
) -> Result<(), Error> {
    let u = user.as_ref().unwrap_or_else(|| ctx.author());
    let user_id = &u.id.to_string();

    let balance = ctx.data().db.get_balance(user_id).await?;

    let response = format!("{} has {} Daphne", u.name, balance);
    ctx.say(response).await?;
    Ok(())
}