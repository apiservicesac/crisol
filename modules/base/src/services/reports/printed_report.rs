use super::ReportOutput;

pub enum PrintedReport {
    File(ReportOutput),
    Queued { job_id: i64 },
}
