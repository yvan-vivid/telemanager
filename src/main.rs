mod cli;
mod components;
mod error;
mod ext;
mod model;

use std::sync::Arc;

use clap::Parser;
use cli::{Cli, Commands};
use components::authorizer::declare_authorized;
use error::Result;
use futures::TryStreamExt;
use grammers_client::Client;
use grammers_mtsender::SenderPool;
use grammers_session::storages::SqliteSession;
use log::{debug, info};

use crate::{
    components::{snapshot_dialogs::show_dialogs, telegram::Telegram},
    error::TeleManagerError,
    model::telegram::{
        message::Message,
        peer_id::{PeerId, PeerKind},
    },
};

async fn print_message(message: Message) -> Result<()> {
    println!("{message:?}");
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let log_level = cli.verbose.log_level_filter();
    env_logger::Builder::new().filter_level(log_level).init();
    debug!("Starting telemanager with arguments: {:?}", cli);

    info!("Creating Telegram client");
    let session = SqliteSession::open("user.session")?;
    let session_handle = Arc::new(session);
    let pool = SenderPool::new(session_handle.clone(), cli.api_id);
    let client = Client::new(&pool);

    let SenderPool {
        runner,
        handle,
        updates,
    } = pool;
    tokio::spawn(runner.run());

    let _ = declare_authorized(&client, &cli.phone, &cli.api_hash).await?;
    info!("Telegram client ready");

    let telegram = Telegram::new(&client);
    let snapshot = telegram.snapshot_dialogs().await?;

    match &cli.command {
        Commands::List => {
            info!("Executing list command");
            show_dialogs(&snapshot);
        }
        Commands::History { dialog_id } => {
            info!("History for dialog {}", dialog_id);
            let peer_id = PeerId::new(PeerKind::Group, *dialog_id);
            telegram
                .read_history(peer_id)
                .map_err(TeleManagerError::from)
                .try_for_each(print_message)
                .await?;
        }
        Commands::Live { dialog_id } => {
            info!("Live for dialog {}", dialog_id);
            let peer_id = PeerId::new(PeerKind::Group, *dialog_id);
            telegram
                .running_history(updates, peer_id)
                .await?
                .map_err(TeleManagerError::from)
                .try_for_each(print_message)
                .await?;
        }
    }

    Ok(())
}
