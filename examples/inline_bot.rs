use telegram_api::filter::command;
use telegram_api::types::InlineQueryResult;
use telegram_api::{AnswerInlineQueryParams, Bot, Dispatcher, Router};

#[tokio::main]
async fn main() -> telegram_api::error::BotResult<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let token = std::env::var("BOT_TOKEN").expect("set BOT_TOKEN in the environment");
    let mut router = Router::new("main");

    router.on_message(command("start"), |ctx| async move {
        ctx.reply(
            "I answer inline queries. In any chat, type @my_bot_name and a query — \
             I will offer the text back in a couple of shapes.",
        )
        .await?;
        Ok(())
    });

    router.on_inline_query(|ctx| async move {
        let query = match ctx.inline_query() {
            Some(query) => query.clone(),
            None => return Ok(()),
        };
        let text = if query.query.trim().is_empty() {
            "nothing (yet)".to_string()
        } else {
            query.query.trim().to_string()
        };
        let results = vec![
            InlineQueryResult::article(
                "echo-1",
                format!("Echo: {text}"),
                format!("You typed: {text}"),
            ),
            InlineQueryResult::article(
                "echo-2",
                format!("Shout: {}", text.to_uppercase()),
                format!("YOU TYPED: {}", text.to_uppercase()),
            )
            .with_thumbnail("https://telegram.org/img/t_full_logo.png"),
        ];
        let params = AnswerInlineQueryParams::new(query.id, results).with_cache_time(5);
        ctx.bot.answer_inline_query(&params).await?;
        Ok(())
    });

    let mut dispatcher = Dispatcher::new(Bot::new(token));
    dispatcher.include_router(router);
    dispatcher.start_polling().await
}
