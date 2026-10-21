//! Example bot: echo every message it receives.

use teloxide::adaptors::CacheMe;
use teloxide::dispatching::{DefaultKey, Dispatcher};
use teloxide::prelude::*;
use teloxide::sugar::bot::BotMessagesExt;
use teloxide::types::Update;
use teloxide_cf_worker::{
    bot,
    runtime::console_error_handler,
    worker::{self, Env},
};

type Bot = CacheMe<teloxide::Bot>;
type HandlerError = Box<dyn std::error::Error + Send + Sync>;

#[bot]
async fn main(env: Env) -> worker::Result<Dispatcher<Bot, HandlerError, DefaultKey>> {
    let token = env.secret("BOT_TOKEN")?.to_string();
    let bot = teloxide::Bot::new(token).cache_me();
    let dispatcher = Dispatcher::builder(bot, Update::filter_message().endpoint(echo_message))
        .error_handler(console_error_handler())
        .build();

    Ok(dispatcher)
}

async fn echo_message(bot: Bot, message: Message) -> Result<(), HandlerError> {
    bot.copy(message.chat.id, &message).await?;
    Ok(())
}
