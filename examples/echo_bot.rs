use telegram_api::filter::command;
use telegram_api::middleware::logging;
use telegram_api::{Bot, BotCommand, Dispatcher, Router};

#[tokio::main]
async fn main() -> telegram_api::error::BotResult<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let token = std::env::var("BOT_TOKEN").expect("set BOT_TOKEN in the environment");
    let bot = Bot::new(token);

    bot.set_my_commands(&[
        BotCommand {
            command: "start".to_string(),
            description: "Start the bot".to_string(),
        },
        BotCommand {
            command: "help".to_string(),
            description: "Show help".to_string(),
        },
        BotCommand {
            command: "ping".to_string(),
            description: "Check that the bot is alive".to_string(),
        },
    ])
    .await?;

    let mut router = Router::new("main");
    router.on_message(command("start"), |ctx| async move {
        ctx.reply("Hello! I echo everything you send me. Try /ping, or just write something.")
            .await?;
        Ok(())
    });
    router.on_message(command("help"), |ctx| async move {
        ctx.reply("/start - say hello\n/help - this text\n/ping - pong\n\nAnything else gets echoed back.")
            .await?;
        Ok(())
    });
    router.on_message(command("ping"), |ctx| async move {
        ctx.reply("Pong!").await?;
        Ok(())
    });
    router.on_any_message(|ctx| async move {
        if let Some(text) = ctx.text().map(|text| text.to_string()) {
            ctx.reply(text).await?;
        }
        Ok(())
    });

    let mut dispatcher = Dispatcher::new(bot);
    dispatcher.include_router(router);
    dispatcher.middleware(logging());
    dispatcher.start_polling().await
}
