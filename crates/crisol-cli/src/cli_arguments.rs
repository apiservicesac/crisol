use std::net::SocketAddr;
use std::path::PathBuf;

use clap::{Parser, Subcommand};
use crisol_jobs::WorkerSettings;
use ipnet::IpNet;

use crate::commands::ServeCommand;
use crate::pdf_engine_choice::PdfEngineChoice;
use crate::server_role::ServerRole;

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

#[derive(Subcommand)]
pub(crate) enum CliCommand {
    /// Create or update the tables of the given modules (never drops anything).
    DbSync {
        #[arg(long, value_delimiter = ',', default_value = "base")]
        modules: Vec<String>,
    },
    /// Install or update modules: schema, module records and data files.
    ModuleInstall {
        #[arg(value_delimiter = ',', default_value = "base")]
        modules: Vec<String>,
    },
    /// Serve the API and the web client, run background jobs and scheduled
    /// actions, or both.
    Serve {
        /// `web`: API and web client; `worker`: jobs and scheduled actions;
        /// `all`: both in one process.
        #[arg(long, value_enum, env = "CRISOL_ROLE", default_value_t = ServerRole::All)]
        role: ServerRole,
        #[arg(long, default_value = "127.0.0.1:8090")]
        listen: SocketAddr,
        /// Folder with the built web client (web/dist).
        #[arg(long)]
        web_dir: Option<PathBuf>,
        /// Send the session cookies over plain HTTP too and leave out HSTS:
        /// only for local development (`make serve`). By default they are
        /// `Secure`, as behind HTTPS.
        #[arg(long)]
        insecure_cookie: bool,
        /// Reverse proxies (addresses or CIDR networks, comma-separated)
        /// whose X-Forwarded-For, -Host and -Proto headers are believed;
        /// from any other peer they are ignored.
        #[arg(
            long,
            env = "CRISOL_TRUSTED_PROXIES",
            value_delimiter = ',',
            default_value = "127.0.0.1/32,::1/128"
        )]
        trusted_proxies: Vec<IpNet>,
        /// Let outgoing connections (SMS gateways, lookup services, SMTP)
        /// reach private and local addresses; by default only public ones,
        /// so database administrators cannot reach the host's network.
        #[arg(long, env = "CRISOL_ALLOW_PRIVATE_EGRESS")]
        allow_private_egress: bool,
        /// Largest uploaded file, in bytes (Odoo's web.max_file_upload_size: 128 MiB).
        #[arg(long, env = "CRISOL_MAX_UPLOAD_SIZE", default_value_t = 128 * 1024 * 1024)]
        max_upload_size: usize,
        /// Jobs a worker process runs at the same time.
        #[arg(long, env = "CRISOL_JOB_WORKERS", default_value_t = WorkerSettings::DEFAULT_CONCURRENCY)]
        job_workers: usize,
        /// Longest run of a job, in seconds; a longer one fails and is retried.
        #[arg(long, env = "CRISOL_JOB_TIMEOUT", default_value_t = WorkerSettings::DEFAULT_JOB_TIMEOUT.as_secs())]
        job_timeout: u64,
        /// Connections to PostgreSQL the process keeps at most: each request
        /// and each running job holds one for its transaction. Size it to the
        /// requests served at once; every process counts against the
        /// server's max_connections.
        #[arg(long, env = "CRISOL_DB_POOL_SIZE", default_value_t = ServeCommand::DEFAULT_POOL_SIZE)]
        db_pool_size: u32,
        /// Seconds a request waits for a free connection before failing.
        #[arg(long, env = "CRISOL_DB_ACQUIRE_TIMEOUT", default_value_t = ServeCommand::DEFAULT_ACQUIRE_TIMEOUT.as_secs())]
        db_acquire_timeout: u64,
        /// The engine that prints reports as PDF. Without its program (or
        /// with `none`) reports print as HTML only.
        #[arg(long, env = "CRISOL_PDF_ENGINE", value_enum, default_value_t = PdfEngineChoice::PaperMuncher)]
        pdf_engine: PdfEngineChoice,
        /// The `paper-muncher` program; by default the one on PATH, else
        /// /opt/paper-muncher/bin/paper-muncher (where its packages install it).
        #[arg(long, env = "CRISOL_PAPER_MUNCHER_PATH")]
        paper_muncher_path: Option<PathBuf>,
    },
    /// Print the translation template (.pot) of a module, or with `--lang` its .po file.
    I18nExport {
        module: String,
        /// Language of the .po file (`es`, `es_419`, `es_PE`); its translations
        /// come from the module's current files of that language.
        #[arg(long)]
        lang: Option<String>,
    },
    /// Activate languages (`es_PE,pt_BR`) and load every installed module's terms for them.
    LanguageInstall {
        #[arg(value_delimiter = ',', required = true)]
        codes: Vec<String>,
        /// Also replace the translations of `noupdate` records.
        #[arg(long)]
        overwrite: bool,
    },
    /// Import Odoo permissions (`ir.model.access.csv`, `ir.access.csv`, XML
    /// with `ir.rule` or `ir.access` records) as Crisol permissions.
    PermissionImport {
        /// Module the external identifiers belong to.
        #[arg(long)]
        module: String,
        #[arg(required = true)]
        files: Vec<PathBuf>,
    },
    /// Set a user's password, read from the CRISOL_PASSWORD environment variable.
    UserPassword { login: String },
    /// Print the final XML of a view with every installed extension applied.
    View {
        xml_id: String,
        #[arg(long, value_delimiter = ',', default_value = "base")]
        modules: Vec<String>,
    },
    /// Show a model (`res.partner`) or a method chain (`res.partner.archive`).
    Inspect {
        target: String,
        #[arg(long, value_delimiter = ',', default_value = "base")]
        modules: Vec<String>,
    },
    /// Delete the stored contents no attachment uses any more.
    AttachmentGc {
        /// Keep contents written during the last minutes (transactions in flight).
        #[arg(long, default_value_t = 60)]
        grace_minutes: u64,
    },
    /// Measure the ORM on a throw-away database.
    Bench {
        #[arg(long, default_value_t = 100_000)]
        records: usize,
        /// Modules to install besides the benchmark's own (`base`, `mail`).
        #[arg(long, value_delimiter = ',', default_value = "base")]
        modules: Vec<String>,
        /// Run the contact steps as this login, with their permissions.
        #[arg(long)]
        user: Option<String>,
        /// Check the statements of each step against this reference
        /// (`bench/reference.json`); fails over a budget.
        #[arg(long)]
        check: Option<PathBuf>,
    },
}
