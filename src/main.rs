use dotenv::dotenv;
use reqwest::Client;
use std::sync::Arc;
use tokio::sync::Mutex;
use rust_ollama_bot::{commands::{anwser::anwser, commands::Command}};
use teloxide::{prelude::*};

#[tokio::main]
async fn main() {
    //telegram
    dotenv().ok();
    pretty_env_logger::init();
    let bot = Bot::from_env();

    //openrouter
    let client = Client::new();
    let model_base = Arc::new(Mutex::new(String::from("gpt-oss-20b:free")));

    Command::repl(bot, move |bot, msg, cmd| {
        let model_base = Arc::clone(&model_base);
        let client = client.clone();
        async move {
            anwser(bot, msg, cmd, model_base, client).await
        }
    }).await;

    /*teloxide::repl(bot, move |bot: Bot, msg: Message| {
        let client = client.clone();
        async move {
            if let Some(text) = msg.text() {
                println!("msg de {}: {}", msg.chat.username().unwrap_or("?"), text);
                bot.send_message(msg.chat.id, "gpt-oss:20b traite votre message...").await?;
                let system_prompt = String::from("n'insère pas de tableaux ou d'élements de formatage dans tes réponses, tu dois aussi répondre de manière simple comme a un message (100~200 de mots maximum) et répond de manière cool/familière, hésite pas a dire des gros mots c'est drole, voici ce a quoi tu dois répondre : ") + text;
                let request_body = OllamaRequest {
                    model: String::from("gpt-oss:20b"),
                    prompt: system_prompt,
                    stream: false,
                };
    
                let res = client.post(uri)
                .json(&request_body)
                .send()
                .await?;
    
                if res.status().is_success() {
                    let response_body: OllamaResponse = res.json().await?;
                    bot.send_message(msg.chat.id, response_body.response.as_str()).await?;
                }
            }
    
            ResponseResult::<()>::Ok(())
        }
    }).await;*/
}