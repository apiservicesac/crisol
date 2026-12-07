use std::path::PathBuf;

use clap::Parser;

use crate::cli_command::CliCommand;

/// Command line of the `crisol` binary.
#[derive(Parser)]
#[command(name = "crisol", version, about = "Crisol ERP")]
pub(crate) struct CliArguments {
    #[arg(
        long,
        env = "DATABASE_URL",
        global = true,
        default_value = "postgres://crisol:crisol@127.0.0.1:55432/crisol"
    )]
    pub database_url: String,
    /// Folder with XML-only modules (like Odoo's addons_path).
    #[arg(long, env = "CRISOL_ADDONS_PATH", global = true)]
    pub addons_path: Option<PathBuf>,
    /// Folder of the attachment contents; `filestore/<database name>` by default.
    #[arg(long, env = "CRISOL_FILESTORE", global = true)]
    pub filestore: Option<PathBuf>,
    #[command(subcommand)]
    pub command: CliCommand,
}
