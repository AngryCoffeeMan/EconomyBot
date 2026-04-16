use poise::{Framework, FrameworkOptions, PrefixFrameworkOptions};
use poise::builtins::register_globally;
use serenity::client::ClientBuilder;
use serenity::prelude::GatewayIntents;
use database::Database;

type Error = Box<dyn std::error::Error + Send + Sync>;
type Context<'a> = poise::Context<'a, (), Error>;

#[poise::command(slash_command, prefix_command, aliases("bal"))]
async fn balance(
    ctx: Context<'_>,
    #[description = "Selected user"] user: Option<poise::serenity_prelude::User>,
) -> Result<(), Error> {
    let u = user.as_ref().unwrap_or_else(|| ctx.author());
    let response = format!("{} has no money, lol.", u.name);
    ctx.say(response).await?;
    Ok(())
}

pub async fn start_bot(token: String, database: &Database) {
    let framework = Framework::builder()
        .options(FrameworkOptions {
            commands: vec![balance()],
            prefix_options: PrefixFrameworkOptions {
                prefix: Some("-".into()),
                ..Default::default()
            },
            ..Default::default()
        })
        .setup(|ctx, _ready, framework| {
            Box::pin(async move {
                register_globally(ctx, &framework.options().commands).await?;
                Ok(())
            })
        })
        .build();

    let intents = GatewayIntents::GUILD_MESSAGES
        | GatewayIntents::MESSAGE_CONTENT;
    let mut client = ClientBuilder::new(token, intents)
        .framework(framework)
        .await.expect("Failed to build client");

    client.start().await.expect("Failed to start bot");
}