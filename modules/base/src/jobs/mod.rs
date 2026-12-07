//! The job handlers of base: Odoo's autovacuum and the cleanups it runs,
//! and the printing of large reports.

mod attachment_files_cleanup;
mod autovacuum;
mod cron_trigger_cleanup;
mod device_log_cleanup;
mod expired_api_keys_cleanup;
mod expired_sessions_cleanup;
mod finished_jobs_cleanup;
mod report_batch;
mod transient_records_cleanup;
mod user_log_cleanup;

pub use attachment_files_cleanup::AttachmentFilesCleanup;
pub use autovacuum::Autovacuum;
pub use cron_trigger_cleanup::CronTriggerCleanup;
pub use device_log_cleanup::DeviceLogCleanup;
pub use expired_api_keys_cleanup::ExpiredApiKeysCleanup;
pub use expired_sessions_cleanup::ExpiredSessionsCleanup;
pub use finished_jobs_cleanup::FinishedJobsCleanup;
pub use report_batch::ReportBatch;
pub use transient_records_cleanup::TransientRecordsCleanup;
pub use user_log_cleanup::UserLogCleanup;
