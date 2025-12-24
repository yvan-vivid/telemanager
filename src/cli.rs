use clap::{Parser, Subcommand};
use clap_verbosity_flag::{InfoLevel, Verbosity};

/// Telegram Manager CLI
///
/// A tool to manage Telegram dialogs and messages from the command line
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct Cli {
    /// Verbosity level
    #[command(flatten)]
    pub verbose: Verbosity<InfoLevel>,

    /// Telegram API ID (can also be set via TELEGRAM_API_ID environment variable)
    #[arg(long, env = "TELEGRAM_API_ID")]
    pub api_id: i32,

    /// Telegram API hash (can also be set via TELEGRAM_API_HASH environment variable)
    #[arg(long, env = "TELEGRAM_API_HASH")]
    pub api_hash: String,

    /// Phone number for authentication
    #[arg(long, env = "TELEGRAM_PHONE")]
    pub phone: String,

    /// Path to session file
    #[arg(long, default_value = "telemanager.session")]
    pub session_path: String,

    /// Subcommands
    #[command(subcommand)]
    pub command: Commands,
}

/// Available commands
#[derive(Subcommand, Debug)]
pub enum Commands {
    /// List all dialogs the user is subscribed to
    List,

    /// Show message history for a specific dialog
    History {
        /// The dialog ID to show history for
        dialog_id: i64,
    },

    /// Listen to given dialog
    Live {
        /// The dialog ID to listen to
        dialog_id: i64,
    },
}
