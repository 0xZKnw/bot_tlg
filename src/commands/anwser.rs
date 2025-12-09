use std::{env, sync::Arc};
use reqwest::Client;
use tokio::sync::Mutex;
use teloxide::{Bot, prelude::{Requester, ResponseResult}, types::Message};
use super::commands::Command;
use dotenv::dotenv;
use serde_json::json;

const AVAILABLE_MODELS: [&str; 2] = ["gpt-oss-20b:free", "tngtech/deepseek-r1t2-chimera:free"];

const SYSTEM_PROMPT: &str = "répond sous forme d'un message, pas de formatage et ta réponse doit être de environ 200 mots maximum (le mieux serait vraiment court). répond à ceci : ";

pub async fn anwser(bot: Bot, msg: Message, cmd: Command, model_base: Arc<Mutex<String>>, client: Client) -> ResponseResult<()> {
    dotenv().ok();
    match cmd {
        Command::List => {
            let list = String::from("- gpt-oss-20b:free\n- tngtech/deepseek-r1t2-chimera:free");
            bot.send_message(msg.chat.id, list).await?;
        }
        Command::Model(model) => {
            if AVAILABLE_MODELS.contains(&model.as_str()) {
                let mut model_base = model_base.lock().await;
                let msg_send = format!("{} changed to {}", *model_base, model);
                *model_base = model;
                bot.send_message(msg.chat.id, msg_send).await?;
            } else {
                bot.send_message(msg.chat.id, format!("{} n'est pas un model connu", model)).await?;
            }
        }
        Command::Actual => {
            let model = model_base.lock().await;
            bot.send_message(msg.chat.id, format!("your actual model is {}", *model)).await?;
        }
        Command::Send(prompt) => {
            let api_key = env::var("OPENROUTER_API_KEY")
                .expect("env var not defined");
            let model = model_base.lock().await;

            bot.send_message(msg.chat.id, format!("{} is thinking...", *model)).await?;

            let response = client
            .post("https://openrouter.ai/api/v1/chat/completions")
            .header("Authorization", format!("Bearer {}", api_key))
            .header("HTTP-Referer", "https://0xzknw.me")
            .header("X-Title", "Bot_Tlg")
            .json(&json!({
                "model": *model,
                "messages": [
                    {"role": "user", "content": format!("{}{}", SYSTEM_PROMPT, prompt)}
                ]
            })).send().await?;

            let json_resp: serde_json::Value = response.json().await?;

            if let Some(content) = json_resp["choices"][0]["message"]["content"].as_str() {
                bot.send_message(msg.chat.id, content).await?;
            }
        }
        Command::Help => {
            bot.send_message(msg.chat.id, "- list : return the list of all of the models\n- model : change the model (use like : /model name)\n- actual : return the actual model\n- send : send prompt to the model (use like : /send prompt)").await?;
        }
    };
    Ok(())
}