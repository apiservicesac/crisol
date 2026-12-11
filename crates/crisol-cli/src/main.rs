//! The `crisol` command line: serve, install modules, manage the database.

#[cfg(feature = "bench")]
mod bench;
mod cli_arguments;
mod cli_command;
mod commands;
mod filestore_location;
mod installed_modules;
mod module_catalog;
mod pdf_engine_choice;
mod serve_options;
mod server_role;
mod termination_signal;

use std::time::Duration;

use clap::Parser;

#[cfg(feature = "bench")]
use bench::BenchOptions;
use cli_arguments::CliArguments;
use cli_command::CliCommand;
use filestore_location::FilestoreLocation;
use module_catalog::ModuleCatalog;
use serve_options::ServeOptions;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();
    let arguments = CliArguments::parse();
    let catalog = ModuleCatalog::load(arguments.addons_path.as_deref())?;
    let database_url = arguments.database_url.as_str();
    match arguments.command {
        CliCommand::DbSync { modules } => {
            commands::DatabaseSyncCommand::run(database_url, &catalog, &modules).await?
        }
        CliCommand::ModuleInstall { modules } => {
            commands::ModuleInstallCommand::run(database_url, &catalog, &modules).await?
        }
        CliCommand::Serve {
            role,
            listen,
            web_dir,
            insecure_cookie,
            trusted_proxies,
            allow_private_egress,
            max_upload_size,
            job_workers,
            job_timeout,
            db_pool_size,
            db_acquire_timeout,
            pdf_engine,
            paper_muncher_path,
        } => {
            let options = ServeOptions {
                role,
                listen,
                web_directory: web_dir,
                secure_cookie: !insecure_cookie,
                trusted_proxies,
                allow_private_egress,
                filestore: FilestoreLocation::resolve(
                    arguments.filestore.as_deref(),
                    database_url,
                )?,
                max_upload_bytes: max_upload_size,
                job_workers,
                job_timeout: Duration::from_secs(job_timeout),
                db_pool_size,
                db_acquire_timeout: Duration::from_secs(db_acquire_timeout),
                pdf_engine,
                paper_muncher_path,
            };
            commands::ServeCommand::run(database_url, &catalog, options).await?
        }
        CliCommand::I18nExport { module, lang } => {
            commands::TranslationExportCommand::run(&catalog, &module, lang.as_deref())?
        }
        CliCommand::PermissionImport { module, files } => {
            commands::PermissionImportCommand::run(database_url, &catalog, &module, &files).await?
        }
        CliCommand::LanguageInstall { codes, overwrite } => {
            commands::LanguageInstallCommand::run(database_url, &catalog, &codes, overwrite).await?
        }
        CliCommand::UserPassword { login } => {
            commands::UserPasswordCommand::run(database_url, &catalog, &login).await?
        }
        CliCommand::View { xml_id, modules } => {
            commands::ViewCommand::run(database_url, &catalog, &modules, &xml_id).await?
        }
        CliCommand::Inspect { target, modules } => {
            commands::InspectCommand::run(&catalog, &target, &modules)?
        }
        CliCommand::AttachmentGc { grace_minutes } => {
            let filestore =
                FilestoreLocation::resolve(arguments.filestore.as_deref(), database_url)?;
            commands::AttachmentGcCommand::run(database_url, &catalog, &filestore, grace_minutes)
                .await?
        }
        #[cfg(feature = "bench")]
        CliCommand::Bench {
            records,
            modules,
            user,
            check,
        } => {
            let options = BenchOptions {
                records,
                modules,
                user,
                reference: check,
            };
            commands::BenchCommand::run(database_url, &catalog, options).await?
        }
    }
    Ok(())
}
