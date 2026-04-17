mod econ;
mod error;

use error::{Error, Result};

use poise::{Framework, FrameworkOptions, PrefixFrameworkOptions};
use poise::builtins::register_globally;
use serenity::client::ClientBuilder;
use serenity::prelude::GatewayIntents;
use database::Database;

struct Data {
    pub db: &'static Database,
}

type Context<'a> = poise::Context<'a, Data, Error>;

/// Get details of commands
#[poise::command(prefix_command, track_edits, slash_command)]
pub async fn help(
    ctx: Context<'_>,
    #[description = "Specific command to show help about"] command: Option<String>,
) -> Result<()> {
    let config = poise::builtins::PrettyHelpConfiguration {
        extra_text_at_bottom: "Type -help command for more info on a command.",
        ..Default::default()
    };

    poise::builtins::pretty_help(ctx, command.as_deref(), config).await?;
    Ok(())
}

pub async fn start_bot(token: String, database: &'static Database) {
    let framework = Framework::builder()
        .options(FrameworkOptions {
            commands: vec![
                help(),
                econ::balance()
            ],
            prefix_options: PrefixFrameworkOptions {
                prefix: Some("-".into()),
                ..Default::default()
            },
            ..Default::default()
        })
        .setup(move |ctx, _ready, framework| {
            Box::pin(async move {
                register_globally(ctx, &framework.options().commands).await?;
                Ok(Data { db: database })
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