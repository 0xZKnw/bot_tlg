use teloxide::utils::command::{BotCommands};

#[derive(BotCommands, Clone)]
#[command(rename_rule = "lowercase", description = "all the commands :")]
pub enum Command {
    #[command(description = "List all of the models")]
    List,

    #[command(description = "change the model")]
    Model(String),

    #[command(description = "return the actual model")]
    Actual,

    #[command(description = "send prompt to the model")]
    Send(String),

    #[command(description = "return all the commands")]
    Help,

    #[command(description = "return infos of the model")]
    Infos(String)
}