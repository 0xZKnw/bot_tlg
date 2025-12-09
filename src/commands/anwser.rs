use std::{env, sync::Arc};
use reqwest::Client;
use tokio::sync::Mutex;
use teloxide::{Bot, prelude::{Requester, ResponseResult}, types::Message};
use super::commands::Command;
use dotenv::dotenv;
use serde_json::json;

const AVAILABLE_MODELS: [&str; 3] = ["gpt-oss-20b:free", "tngtech/deepseek-r1t2-chimera:free", "moonshotai/kimi-k2:free"];

const SYSTEM_PROMPT: &str = "tu es BOT_TLG, un bot telegram appartenant a 0xZKnw, répond sous forme d'un message, pas de formatage et ta réponse doit être de environ 200 mots maximum (le mieux serait vraiment court). répond à ceci : ";

pub async fn anwser(bot: Bot, msg: Message, cmd: Command, model_base: Arc<Mutex<String>>, client: Client) -> ResponseResult<()> {
    dotenv().ok();
    match cmd {
        Command::List => {
            let list = String::from("- gpt-oss-20b:free\n- moonshotai/kimi-k2:free\n- tngtech/deepseek-r1t2-chimera:free (reasoning)\n\n(change model via /model name)");
            bot.send_message(msg.chat.id, list).await?;
        }
        Command::Model(model) => {
            if AVAILABLE_MODELS.contains(&model.as_str()) {
                let mut model_base = model_base.lock().await;
                let msg_send = format!("{} changed to {}", *model_base, model);
                *model_base = model;
                bot.send_message(msg.chat.id, msg_send).await?;
            } else {
                bot.send_message(msg.chat.id, format!("{} is an unknown model", model)).await?;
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

            if *model == "tngtech/deepseek-r1t2-chimera:free" {
                bot.send_message(msg.chat.id, format!("{} is processing... (reasoning models can take longer to reply)", *model)).await?;
            } else {
                bot.send_message(msg.chat.id, format!("{} is processing...", *model)).await?;
            }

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
            bot.send_message(msg.chat.id, "- list : return the list of all of the models\n- model : change the model (use like : /model name)\n- actual : return the actual model\n- infos : return infos from a model (use like : /infos name)\n- send : send prompt to the model (use like : /send prompt)").await?;
        }
        Command::Infos(model) => {
            if model == "gpt-oss-20b:free" {
                bot.send_message(msg.chat.id, "gpt-oss-20b is an open-weight 21B parameter model released by OpenAI under the Apache 2.0 license. It uses a Mixture-of-Experts (MoE) architecture with 3.6B active parameters per forward pass, optimized for lower-latency inference and deployability on consumer or single-GPU hardware. The model is trained in OpenAI’s Harmony response format and supports reasoning level configuration, fine-tuning, and agentic capabilities including function calling, tool use, and structured outputs.").await?;
            } else if model == "moonshotai/kimi-k2:free" {
                bot.send_message(msg.chat.id, "Kimi K2 Instruct is a large-scale Mixture-of-Experts (MoE) language model developed by Moonshot AI, featuring 1 trillion total parameters with 32 billion active per forward pass. It is optimized for agentic capabilities, including advanced tool use, reasoning, and code synthesis. Kimi K2 excels across a broad range of benchmarks, particularly in coding (LiveCodeBench, SWE-bench), reasoning (ZebraLogic, GPQA), and tool-use (Tau2, AceBench) tasks. It supports long-context inference up to 128K tokens and is designed with a novel training stack that includes the MuonClip optimizer for stable large-scale MoE training.").await?;
            } else if model == "tngtech/deepseek-r1t2-chimera:free" {
                bot.send_message(msg.chat.id, "DeepSeek-TNG-R1T2-Chimera is the second-generation Chimera model from TNG Tech. It is a 671 B-parameter mixture-of-experts text-generation model assembled from DeepSeek-AI’s R1-0528, R1, and V3-0324 checkpoints with an Assembly-of-Experts merge. The tri-parent design yields strong reasoning performance while running roughly 20 % faster than the original R1 and more than 2× faster than R1-0528 under vLLM, giving a favorable cost-to-intelligence trade-off. The checkpoint supports contexts up to 60 k tokens in standard use (tested to ~130 k) and maintains consistent <think> token behaviour, making it suitable for long-context analysis, dialogue and other open-ended generation tasks.").await?;
            } else {
                bot.send_message(msg.chat.id, format!("{} is an unknown model", model)).await?;
            }
        }
    };
    Ok(())
}