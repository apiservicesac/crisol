# 10 · Jobs and scheduled actions

Background work runs in PostgreSQL, without a broker: modules queue jobs in the transaction that needs them, workers claim them with `FOR UPDATE SKIP LOCKED`, and Odoo 19's scheduled actions (`ir.cron`) queue jobs when they are due. The runtime is the `crisol-jobs` crate; the models, the handlers of base and the screens live in `base`.

## Processes

```
crisol serve                     # --role all: API, web client, job workers and scheduler
crisol serve --role web          # API and web client only, to scale behind a load balancer
crisol serve --role worker       # job workers and scheduler only
```

| Option | Environment | Default | |
|---|---|---|---|
| `--role web\|worker\|all` | `CRISOL_ROLE` | `all` | what the process runs |
| `--job-workers N` | `CRISOL_JOB_WORKERS` | 2 | jobs run at the same time (Odoo's `max_cron_threads`) |
| `--job-timeout SECONDS` | `CRISOL_JOB_TIMEOUT` | 900 | longest run of a job |
| `--db-pool-size N` | `CRISOL_DB_POOL_SIZE` | 16 | PostgreSQL connections the process keeps at most |
| `--db-acquire-timeout SECONDS` | `CRISOL_DB_ACQUIRE_TIMEOUT` | 30 | how long a request or job waits for a free connection |

Every request and every running job holds one connection for its transaction, so a process serves at most `--db-pool-size` of them at once and the rest wait their turn (up to `--db-acquire-timeout`, then fail). Size the pool to the requests a web process should run at the same time (a few per CPU core of PostgreSQL is usually the most it can use), plus `--job-workers` with `all`, and keep the sum of every process's pool under PostgreSQL's `max_connections`.

A worker process runs `JobWorkerPool`: `--job-workers` job workers and one scheduler. Any number of worker processes can run against the same database; the locking below keeps every job and every call of a cron to one worker. With `all`, the workers share the server's pool, registry (`RegistryHandle`: modules installed from the settings are seen by the next job), permission cache and attachment store. Ctrl+C or `SIGTERM` stops the process gracefully: the server finishes the requests in flight, each worker finishes the job it runs and claims no other.

## Models

| Model | Holds |
|---|---|
| `crisol.job` | A job: `name`, `handler`, `arguments` (JSON), `state`, `priority` (0 first, 10 by default), `date_scheduled` (not before), `date_started`, `date_done`, `attempts`, `max_attempts` (5 by default), `lease_expiration_date`, `worker` (`host:pid/n`), `error`, `cron_id`, `user_id`. |
| `ir.cron` | Odoo 19's scheduled action: `name`, `model_id`, `handler` and `arguments` (instead of Python code), `user_id`, `active`, `interval_number`, `interval_type` (minutes, hours, days, weeks, months), `nextcall`, `lastcall`, `priority`, `failure_count`, `first_failure_date`. `interval_number` must be positive. |
| `ir.cron.trigger` | `cron_id`, `call_at`: an extra call of a cron (Odoo's `_trigger`), as soon as possible when `call_at` has passed. |

Administrators (`base.group_system`) manage scheduled actions and triggers, as in Odoo, and may read, edit, cancel, requeue and delete jobs.

### States of a job

```
pending ──claim──▶ running ──success──▶ done
   ▲                  │
   └──retry (wait)────┤ failure, timeout, panic, worker died
                      └──last attempt──▶ failed
pending ──Cancel──▶ cancelled        failed / cancelled ──Requeue──▶ pending
```

## Queuing a job

```rust
let job_id = JobQueue::enqueue(
    environment,
    NewJob::new("sale.send_quotation")
        .arguments(json!({"order_id": 42}))
        .priority(5)
        .scheduled_at(tomorrow)      // optional
        .max_attempts(3)             // optional
        .run_as(user_id),            // the environment's user by default
)
.await?;
```

The row is inserted in the caller's transaction (the outbox pattern): if the request rolls back, the job never existed; workers only see it once the request commits. The handler must be registered by an installed module. `JobQueue::cancel` takes pending jobs out of the queue and `JobQueue::requeue` queues failed and cancelled ones again with all their attempts (the Cancel and Requeue buttons, `action_cancel` and `action_requeue`).

## Handlers

A handler is named `<module>.<name>` (its `name()`) and registered by its module, so only installed modules have handlers:

```rust
pub struct SendQuotation;

impl SendQuotation {
    pub const NAME: &'static str = "sale.send_quotation";
}

impl JobHandler for SendQuotation {
    fn name(&self) -> &str {
        Self::NAME
    }

    fn run<'a>(
        &'a self,
        environment: &'a mut Environment,
        job: &'a JobRun,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async move { /* job.arguments, job.attempt, job.cron_id, job.last_call */ Ok(()) })
    }
}

JobHandlers::register(registry, SendQuotation);
```

`JobRun` carries the job's id, arguments, attempt number, cron and the cron's `lastcall` (Odoo's `lastcall` context key). A handler that answers `autovacuum() = true` also runs in base's daily cleanup (Odoo's `@api.autovacuum`). `Registry::job_handlers` lists them; `ir.cron.handler` is a selection of them.

## Workers

1. **Claim.** In a short transaction, a worker updates the most urgent due pending job (`priority`, then `date_scheduled`, then `id`) chosen with `SELECT … FOR UPDATE SKIP LOCKED LIMIT 1`: it becomes `running`, `attempts` grows by one, `worker` and a lease (5 minutes) are written, and the claim commits so the queue shows the job running. Workers claiming at the same time never take the same row.
2. **Run.** In a new transaction the worker locks the job's row (`FOR UPDATE`) for the whole run, sets `statement_timeout` to the job timeout, takes the job's user (companies, language, timezone and permission policy; the superuser when the job has none) and runs the handler within the timeout. On success the job becomes `done` in the same transaction as its work, which commits together.
3. **Failure.** An error, a timeout or a panic rolls the work back; a new transaction records the error and queues the job again after `RetryBackoff::delay` (30 s after the first attempt, doubling up to an hour), or marks it `failed` after its last attempt.
4. **Recovery.** The scheduler takes back `running` jobs whose lease is over and whose row no transaction holds: a living worker keeps its row locked while the handler runs, so only the jobs of dead workers (their connection closed, their lock released) are queued again, or failed when that was their last attempt.

Every update after the claim is fenced by the claim (`state = running` and the same `attempts`): a worker whose job was taken back changes nothing and its work is rolled back.

## Scheduled actions

Every poll interval (1 s) the scheduler of each worker process queues the jobs of the due crons. A cron is due when it is `active`, its `nextcall` or one of its triggers has come, and it has no job `pending` or `running`. The crons are locked with `FOR NO KEY UPDATE SKIP LOCKED` in a `REPEATABLE READ` transaction: a second scheduler skips the rows the first holds, and fails to lock a row changed since its snapshot (and tries again at the next tick), so a call is queued once.

Queuing a cron's job, in the same transaction:

- inserts a job of the cron's handler, arguments, priority and user, named after the cron (in English, as Odoo's `cron_name`), with `max_attempts = 1`: as in Odoo, a failure waits for the next call;
- moves `nextcall` past now by whole intervals, skipping missed calls and keeping the rhythm (Odoo's `_reschedule_later`). Months keep the day of the month, the last one in shorter months. Crisol adds the interval in UTC, Odoo in the user's timezone; they differ only across a daylight saving change;
- deletes the triggers that have come.

When the job ends, the cron records it as Odoo 19's `_update_failure_count`: success sets `lastcall` and clears `failure_count` and `first_failure_date`; a failure sets `lastcall`, counts one more failure and remembers the first one. A cron that reaches 5 consecutive failures whose first is more than 7 days old is deactivated, its counters cleared, and a warning is logged (Odoo's `MIN_FAILURE_COUNT_BEFORE_DEACTIVATION` and `MIN_DELTA_BEFORE_DEACTIVATION`).

**Run Manually** (`method_direct_trigger`, for writers of `ir.cron`) queues the cron's job at once, active or not, moving a due `nextcall` and deleting due triggers as the scheduler does. It refuses with "This scheduled action is already running." while the cron is being queued or has a job pending or running. Odoo runs the action inside the request instead; in Crisol the job shows in the Jobs list with its result.

## What base ships

`base.autovacuum_job`, Odoo's "Base: Auto-vacuum internal data": every day, priority 3, as the administrator, handler `base.autovacuum`. It runs every autovacuum handler, each in a savepoint, so one that fails is rolled back and logged without stopping the others:

| Handler | Odoo | Deletes |
|---|---|---|
| `base.transient_vacuum` | `_transient_vacuum` | rows of transient models written over an hour ago (`TransientVacuum::vacuum_all`) |
| `base.attachment_gc` | `_gc_file_store` | stored contents no attachment references, older than an hour (`crisol attachment-gc`) |
| `base.session_gc` | session vacuum, `res.device.log` `__update_revoked` | expired sessions; devices and device log entries without a session are marked revoked |
| `base.device_log_gc` | `_gc_device_log` | device log entries superseded by a newer one of the same session, platform, browser and address |
| `base.user_log_gc` | `_gc_user_logs` | logins but the last of each user |
| `base.api_key_gc` | `_gc_user_apikeys` | expired API keys |
| `base.cron_trigger_gc` | `_gc_cron_triggers` | triggers of inactive crons older than a week |
| `base.job_gc` | (queue_job's vacuum) | jobs done or cancelled over 30 days ago; failed jobs stay |

Base also registers `base.report_render_batch`, which prints reports of many records outside the request (`docs/13-reports.md`). Odoo base has no other periodic task Crisol shares (its currency rates update belongs to Invoicing). `mail` adds Odoo's "Mail: Email Queue Manager" (`mail.ir_cron_mail_scheduler_action`, hourly, handler `mail.process_email_queue`), which every queued email triggers (`docs/11-messaging.md`). `sms` adds "SMS: SMS Queue Manager" (`sms.ir_cron_sms_scheduler_action`, daily, handler `sms.process_queue`), which every queued SMS triggers, and the auto-vacuum handler `sms.sms_gc` (`docs/12-phone-sms-and-sign-in.md`).

## Screens

| Screen | URL | Menu |
|---|---|---|
| Scheduled Actions (Run Manually in the form), opened on Odoo's All filter | `/crisol/crons` | Settings ▸ Technical ▸ Automation ▸ Scheduled Actions |
| Scheduled Actions Triggers | `/crisol/cron-triggers` | Settings ▸ Technical ▸ Automation ▸ Scheduled Actions Triggers |
| Jobs: name, handler, dates, attempts and state; Cancel and Requeue in the form | `/crisol/jobs` | Settings ▸ Technical ▸ Automation ▸ Jobs |

Like the rest of Technical, they show in developer mode.

## Differences from Odoo

- Handlers in Rust named by modules replace server actions with Python code; `model_id` is informative.
- Crons run through jobs, so Run Manually queues instead of running in the request, and every run leaves a job with its error.
- Odoo's progress API (`ir.cron.progress`, `_commit_progress`, partially done runs) is not there: a handler runs in one transaction and queues follow-up jobs if it needs to split its work.
- Jobs retry with a growing wait; Odoo's crons do not retry, and Crisol's cron jobs do not either.
