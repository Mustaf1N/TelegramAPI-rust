use telegram_api::filter::{callback_data, command, state_is};
use telegram_api::keyboards::InlineKeyboardBuilder;
use telegram_api::{Bot, Dispatcher, Router, State};

const ASK_NAME: &str = "Survey:name";
const ASK_AGE: &str = "Survey:age";
const ASK_CONFIRM: &str = "Survey:confirm";

#[tokio::main]
async fn main() -> telegram_api::error::BotResult<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let token = std::env::var("BOT_TOKEN").expect("set BOT_TOKEN in the environment");
    let mut router = Router::new("survey");

    router.on_message(command("start"), |ctx| async move {
        ctx.fsm.set_state(Some(State(ASK_NAME.to_string()))).await?;
        ctx.reply("A tiny survey. What is your name? (/cancel to stop)")
            .await?;
        Ok(())
    });
    router.on_message(command("cancel"), |ctx| async move {
        ctx.fsm.clear().await?;
        ctx.reply("Cancelled. Send /start to try again.").await?;
        Ok(())
    });

    router.on_message(state_is(&[ASK_NAME]), |ctx| async move {
        let name = ctx.text().unwrap_or("").trim().to_string();
        if name.is_empty() {
            ctx.reply("Please send your name as text.").await?;
            return Ok(());
        }
        ctx.fsm.set("name", &name).await?;
        ctx.fsm.set_state(Some(State(ASK_AGE.to_string()))).await?;
        ctx.reply(format!("Nice to meet you, {name}! How old are you?"))
            .await?;
        Ok(())
    });

    router.on_message(state_is(&[ASK_AGE]), |ctx| async move {
        let age_text = ctx.text().unwrap_or("").trim().to_string();
        let age: u32 = match age_text.parse() {
            Ok(age) if (0..=150).contains(&age) => age,
            _ => {
                ctx.reply("That does not look like an age. Try again, digits only.")
                    .await?;
                return Ok(());
            }
        };
        ctx.fsm.set("age", age).await?;
        ctx.fsm
            .set_state(Some(State(ASK_CONFIRM.to_string())))
            .await?;
        let name = ctx.fsm.get::<String>("name").await?.unwrap_or_default();
        let keyboard = InlineKeyboardBuilder::new()
            .button("All correct", "survey:confirm")
            .button("Start over", "survey:restart")
            .adjust(&[2])
            .build();
        ctx.reply_with_markup(format!("{name}, {age}. Everything right?"), keyboard)
            .await?;
        Ok(())
    });

    router.on_callback_query(callback_data("survey:confirm"), |ctx| async move {
        let name = ctx.fsm.get::<String>("name").await?.unwrap_or_default();
        let age = ctx.fsm.get::<u32>("age").await?.unwrap_or_default();
        ctx.answer_callback(Some("Saved!")).await?;
        ctx.fsm.clear().await?;
        ctx.reply(format!(
            "Done. {name}, {age} — saved to this chat's dialog memory. \
             In a real bot you would write it to a database here. /start to go again."
        ))
        .await?;
        Ok(())
    });

    router.on_callback_query(callback_data("survey:restart"), |ctx| async move {
        ctx.fsm.set_state(Some(State(ASK_NAME.to_string()))).await?;
        ctx.answer_callback(Some("From the top")).await?;
        ctx.edit_current_text("Restarted. What is your name?")
            .await?;
        Ok(())
    });

    let mut dispatcher = Dispatcher::new(Bot::new(token));
    dispatcher.include_router(router);
    dispatcher.start_polling().await
}
