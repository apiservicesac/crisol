# 11 · Messaging

The `mail` module brings the chatter to Crisol: messages, notes, followers, tracked changes, activities, notifications in an inbox or by email, and the outgoing mail queue. Only what the `mail` provides for the backend is there: no Discuss channels, chat, calls, livechat, website or IAP. `auth_signup` (installed automatically with `mail`) adds invitations and password resets by email. Outgoing mail servers (`ir.mail_server`) belong to `base`.

## Models

| Model | Holds |
|---|---|
| `mail.thread` | Abstract (`docs/06-orm-reference.md`, "Abstract models and mixins"). Models take it with `inherit = MailThread::NAME`: `message_is_follower`, `message_attachment_count`, and the methods below. |
| `mail.activity.mixin` | Abstract: `activity_state`, `activity_user_id`, `activity_type_id`, `activity_date_deadline`, `activity_summary`, the record's open activity with the nearest deadline. |
| `mail.message` | A message of a record (`model`, `res_id`, a record reference): `message_type` (`comment`, `notification`, `email_outgoing`, `user_notification`...), `subtype_id`, `author_id`, `email_from`, `body` (sanitized HTML), `preview`, `attachment_ids`, `partner_ids` (recipients and mentions), `parent_id`, `tracking_value_ids`, `notification_ids`, `message_id`, `record_name`, `is_internal`, `mail_activity_type_id`. |
| `mail.message.subtype` | Discussions (`mail.mt_comment`), Note (`mail.mt_note`, internal) and Activities (`mail.mt_activities`, internal), with the `default`, `internal`, `hidden`, `res_model`, `parent_id`, `relation_field`. |
| `mail.followers` | A partner following a record (`res_model`, `res_id`) and the subtypes it follows. |
| `mail.tracking.value` | One field's value before and after a change, stored by kind (`old_value_integer`/`float`/`char`/`text`/`datetime` and `new_value_*`; a many2one keeps its id and its name, a selection its label). |
| `mail.notification` | A message delivered to one partner: `notification_type` (`inbox` or `email`), `notification_status`, `is_read`, `read_date`, `mail_mail_id`, failure type and reason. |
| `mail.activity.type` | To-Do, Call, Email, Meeting, Document (upload) and Exception, with the icons, delays, categories and decorations. |
| `mail.activity` | Something to do on a record by a user: `res_model`, `res_id`, `res_name`, `activity_type_id`, `summary`, `note`, `date_deadline`, `user_id`, `state` (overdue, today, planned, done, in the user's timezone), `date_done`, `feedback`, `active`. |
| `mail.mail` | An outgoing email: a message (delegation to `mail.message`) with `body_html`, `email_to`, `email_cc`, `recipient_ids`, `state` (outgoing, sent, received, exception, cancel), `failure_type`, `failure_reason`, `scheduled_date`, `auto_delete`, `is_notification` and Crisol's `retry_count`. |
| `mail.template` | An email written once for a model: `subject`, `body_html` (QWeb), `email_from`, `email_to`, `partner_to`, `email_cc`, `reply_to`, `lang`, `mail_server_id`, `auto_delete`. |
| `ir.mail_server` (base) | SMTP host and port, encryption, user and password (a `secret` field: written, never read back nor logged), `from_filter`, `sequence`, Test Connection. |
| `res.users` (field `notification_type`) | By Emails (`email`, default) or In Crisol (`inbox`), in the user form and My Preferences. |

`res.partner` inherits `mail.thread` and `mail.activity.mixin` and tracks `name`, `email`, `phone`, `parent_id` and `vat`. `res.users` and `res.company` take no mixin, and their forms have no chatter.

## What happens on a record

`ThreadObserver` (a `RecordObserver`, `docs/06-orm-reference.md`) does the `mail.thread` overrides of `create`, `write` and `unlink`:

- **Create**: the creating user follows the record with the default subtypes, and a note "Contact created" (the model's label in the user's language) is logged.
- **Write**: the tracked fields whose value changed are logged on one note of type `notification`, with their tracking values; users set in a tracked many2one to `res.users` follow the record.
- **Unlink**: the record's messages, followers and activities are deleted.

While `mail` installs, the records created by the data of earlier modules are not logged.

## Posting and notifying

`message_post` (write access to the record, the `_mail_post_access`) takes `{"body", "subtype_xmlid": "mail.mt_comment" | "mail.mt_note", "partner_ids", "attachment_ids", "subject"}`:

1. The message is created as the superuser with the user's partner as author and `"Name" <email>` as sender; attachments already on the record, and those of no record the poster uploaded, move onto it; others are left where they are.
2. The author follows the record (comments only).
3. `RecipientNotifier` tells the followers subscribed to the subtype and the partners named (mentions), never the author. Internal subtypes (notes, activities) reach internal users only, so a note reaches only the internal users it mentions.
4. Users who chose In Crisol get an inbox notification; every other recipient with an email gets an email notification and is a recipient of one `mail.mail` queued for the message, in the notification layout (the record's name, the message, "Sent by <company> using Crisol").

Mentions are explicit: the composer sends the partners chosen after `@` as `partner_ids`, and the body keeps `@Name` as text.

## Activities

Creating an activity (write access to the record, or as its assignee) makes the assignee follow the record and, when someone else assigned it, posts a `user_notification` message telling the assignee in their inbox or by email ("<user> has just assigned you the following activity"). `action_done` and `action_feedback` (`{"feedback"}`) log "<type> done: <summary>" with the original note and the feedback under the Activities subtype, then archive the activity with its done date. Cancel deletes it. The activity plans, chaining and suggested next activities are not there.

## Activity plans

`mail.activity.plan` lists activities to schedule together (`mail.activity.plan.template`: type, summary, note, someone fixed or asked at launch, and a delay of days, weeks or months before or after the plan date); its `res_model` limits it to one kind of document. The chatter's Activities button opens `mail.activity.schedule` for the record: without a plan it schedules one activity (type, summary, note, deadline, user; `action_schedule_activities`), with one it shows the activities and their dates (`plan_summary`), asks for the date and for the user when a step is asked at launch, and `action_schedule_plan` (`ActivityPlans::launch`) creates them and notes on the record that the plan started. Administrators keep the plans in Settings ▸ Technical ▸ Activities ▸ Activity Plans.

## Access

Messages, followers and activities follow their record through the permission engine's `related` scope on the record reference `res_id` (`docs/08-permissions.md`): reading the record lets one read them, writing it lets one create, change and delete them. On top of that, users read the messages they wrote or received, write and delete the activities assigned to them, and read and mark their own notifications; tracking values follow their message. Administrators manage everything. The chatter's methods check the user's access to the record, then read and write as the superuser.

## Methods of the chatter

| Method | Exposure | Does |
|---|---|---|
| `<model>.mail_thread_data` | read | Everything the chatter shows, in one answer: `{can_write, is_follower, partner_id, messages, followers, activities}`; each message with its author, subtype, attachments and tracking values (field label and type, old and new value). |
| `<model>.message_post` | write | See above; answers the message id. |
| `<model>.message_subscribe` | read | `{"partner_ids", "subtype_ids"}`: follow the record (oneself needs read access, others write access); subtypes given replace the follower's. |
| `<model>.message_unsubscribe` | read | `{"partner_ids"}`, with the same rights. |
| `<model>.mail_follower_subtypes` | read | `{"follower_id"}` → the subtypes a follower may choose, with the ones it follows. |
| `mail.activity.action_done`, `action_feedback` | write | Mark done (with feedback). |
| `mail.activity.systray_activity_groups` | read | The user's open activities by model with their overdue, today and planned counts. |
| `mail.notification.inbox_data` | read | `{"limit", "unread_only"}` → the user's inbox notifications with their message, author and record, and the unread count. |
| `mail.notification.mark_as_read` | write | The given notifications, or all the user's unread ones without ids. |
| `mail.template.send_mail` | write | `{"res_id", "force_send"}`: renders the template for the record and queues it. |
| `mail.mail.send`, `mark_outgoing`, `cancel` | write | Send Now, Retry, Cancel. |

There is no real-time bus yet: the web client polls the open chatter, the inbox counter and the activity menu every 30 seconds and refetches them after every change it makes. Crisol's design (`docs/01-architecture.md`, "Real time") will replace the polling with PostgreSQL `LISTEN/NOTIFY` and Server-Sent Events.

## Outgoing mail

```
message_post / send_mail ──▶ mail.mail (outgoing) ──▶ ir.cron.trigger ──▶ mail.process_email_queue job
                                                                         └─▶ SMTP ──▶ sent / retry / exception
```

- Creating a `mail.mail` triggers the scheduled action "Mail: Email Queue Manager" (`mail.ir_cron_mail_scheduler_action`, hourly otherwise, the `_trigger`), so the worker sends it within a second of the commit (`docs/10-jobs.md`).
- `MailQueue::process` sends the outgoing emails whose `scheduled_date` has come (1000 per run), each to every recipient on its own: its recipient partners as `"Name" <email>`, then the addresses of `email_to`. The server is the email's `mail_server_id`, else the active `ir.mail_server` with the lowest sequence; without one the email fails. The sender is the email's `email_from`, else the `mail.default.from` parameter.
- `SmtpDelivery` (base) talks SMTP through `lettre`: an HTML part and a plain text one derived from it, attachments read from the attachment store, `Message-Id` kept. SMTP runs inside a request only for Test Connection, Send Now and the signup emails; everything else goes through the queue.
- Success: `sent` (deleted with `auto_delete`, as notification emails are), its notifications `sent`. A temporary failure (a 4xx reply, a server down or too slow) keeps the email outgoing with `retry_count` + 1 and `scheduled_date` 5, 10... minutes later, up to `MailQueue::RETRY` (a `RetryPolicy` of 3) attempts; any other failure, or the last attempt, makes it `exception` with the reason, its notifications `exception`. Retry queues it again; Cancel stops it.

The incoming mail (fetchmail, mail gateway, aliases), bounce handling, blacklist, mass mailing and DKIM are not there.

## Templates

`mail.template.send_mail` renders the subject, body, sender, recipients and language for the record and queues a `mail.mail` of type `email_outgoing`. Every template goes through `QwebTemplateRenderer::render` (`docs/13-reports.md`): the body is QWeb (`<p>Dear <t t-out="object.name"/></p>`, `<a t-att-href="ctx.get('signup_url')">`), the other texts are inline templates (`{{ object.partner_id.email }}`, `{{ object.email || 'default' }}`). Templates see `object` (the record), `ctx` (a dict of what the caller gives), `user`, `res_company`, `lang` and `time`. The body is kept as written, directives included; the email it renders is sanitized. `lang` (`{{ object.lang }}`) picks the language the template's translatable texts are read in.

A template carries files and reports: `attachment_ids` go with every email as they are, and each report of `report_template_ids` (dynamic reports) is printed for the record when the template is used, PDF or HTML as its `report_type` says, kept as an attachment of the record and attached (`TemplateReports`). `user_id` is the template's owner.

Its form has three header buttons. Preview (`action_open_preview`) answers the client action `mail_template_preview`: the web client asks `preview` (`{"res_id", "lang"}`) for the email as it would leave for a record, in the recipient's language or the one chosen (the sender, recipients, subject, body and the names of the files and reports), and sends nothing. Add Context Action (`create_action`) creates the server action that sends the template from the Actions menu of its model (`contextual_action_id`, type Send Email); Remove Context Action deletes it.

## Composing an email

`mail.compose.message` is the wizard behind the chatter's expand button and the future Send buttons of documents. It holds the model, the records (`res_ids`, a JSON list), a subject, a body, the recipients (`partner_ids`), attachments, the template it came from and `subtype_is_log`.

- `render_template` (`{"template_id", "res_id"}`) answers the template rendered for a record without sending anything: `subject`, `body`, the `partners` of `partner_to` as `[id, name]` and the `attachments` (`id`, `name`, `mimetype`): the template's files and its dynamic reports, printed for the record. Templates render through `TemplateRendering`, which `send_mail` uses too.
- `action_send_mail` posts the body as a message on each record (`mail.mt_comment`, or a note with `subtype_is_log`) with its subject and attachments; the recipients are notified like mentioned partners, by email or in their inbox. An empty message (no text, no file) is refused.
- `action_save_as_template` keeps the subject and body as a new template of the model, named after the subject, and answers `{"template_id"}`.

Internal users create their own compositions and may create templates; editing and deleting templates stays with administrators.

In the chatter, Send message's expand button opens the composer with what was typed, the attachments and the mentioned partners. It writes with the chatter's editor: plain text in paragraphs, so a template's formatting is shown as its text. Choosing a template fills the subject, the text and the recipients; Save as new template keeps the composition.

## Incoming mail

`fetchmail.server` keeps an IMAP inbox (server, port, SSL/TLS, user, password, priority, and the model whose records new conversations create): Test & Confirm (`button_confirm_login`) logs in and confirms it, Fetch Now (`fetch_mail`) reads it at once, and the «Mail: Fetchmail Service» cron (`mail.fetchmail`, every five minutes) reads every confirmed one. `ImapInbox` (in `crisol-transport`, over the egress policy and rustls, certificates always checked) takes up to fifty unseen messages and marks them seen; `IncomingEmail` parses them. `MailGateway` routes each one: an email already stored (same Message-ID) is skipped; a reply (its In-Reply-To or References name a stored message) goes to that message's document; otherwise the first recipient matching a `mail.alias` (its name and `mail.alias.domain`) decides: post on its `alias_force_thread_id`, or create a record of its model with `alias_defaults` and the subject as name (and the sender's address on a new contact); `alias_contact` lets everyone write, only known contacts, or only the followers of the forced document. Without an alias the server's model creates the record. The message is posted as an incoming email (`message_type` email) with the sender as `email_from`, the contact with that address as author and follower, its copy and its attachments, and notifies the followers. Administrators manage servers, aliases and alias domains in Settings ▸ Technical ▸ Email.

## Copies and scheduled messages

The composer takes `email_cc` (addresses separated by commas): the message keeps it and its email goes out with that copy, even when no contact is notified by email. A `scheduled_date` in the future turns Send into Schedule: `ComposerSending` stores one `mail.scheduled.message` per record (subject, body, author, recipients, attachments, copy, note or message) instead of posting, readable and writable by whoever reads or writes the document. The «Mail: Post scheduled messages» cron (`mail.post_scheduled_messages`, every five minutes) posts the due ones with their author and deletes them; `post_message` posts one right away. The chatter lists them above the messages (`scheduled_messages` in `mail_thread_data`) with Send now and Cancel.

## Real time

`mail` depends on `bus`: `MailBusNotifications` watches messages, followers, notifications and activities and announces them in one statement per change — `mail.thread/updated` on the document's `record:<model>:<id>` channel (with `part` messages, followers or activities), `mail.inbox/updated` on the notified partner's channel and `mail.activity/updated` on the assigned user's. The chatter subscribes to its record while it is open, and the inbox and the activity menu listen to the user's channels; they refresh on these events and poll only every five minutes as a fallback.

## Blacklist

`mail.blacklist` keeps email addresses, normalized (`EmailNormalizer`: the address inside `Name <address>`, trimmed and lowercased) on create and write by `BlacklistNormalizer`, unique and archived instead of deleted. `mail.thread.blacklist` gives the documents that inherit it a stored `email_normalized` and a computed `is_blacklisted`; contacts inherit it, and their form shows Blacklisted beside the email, whose `mail_action_blacklist_remove` opens `mail.blacklist.remove`: Confirm (`action_unblacklist_apply`) archives the entry and notes the reason in its chatter. `add_email` (`BlacklistEntries::add`) blacklists an address again by unarchiving its entry. Administrators manage the list in Settings ▸ Technical ▸ Email ▸ Blacklisted Email Addresses. The blacklist is for mass mailings: notifications and emails sent to a contact still go out.

## Invitations and password resets (`auth_signup`)

- **Invite New Users** in General Settings: `res.users.web_create_users` (base) creates a user per address (login, email and name are the address); `auth_signup` overrides it to email each one `auth_signup.set_password_email`. The widget lists the users who never logged in.
- **Send an Invitation Email** / **Send Password Reset Instructions** on the user form (`action_reset_password`): users who never logged in (`state = new`) get the invitation, the others `auth_signup.reset_password_email`. The emails are sent at once.
- **Reset Password** on the login page: `POST /api/v1/auth/reset_password` emails a link to the user of that login or email; unknown logins send nothing and the page says the same.
- A link is `<web.base.url>/reset-password?token=<token>`. The token is 32 random bytes; the contact keeps only its SHA-256 (`signup_token`), its kind (`signup_type`) and when it expires (`signup_expiration`: `auth_signup.signup.validity.hours`, 144, for invitations; `auth_signup.reset_password.validity.hours`, 4, for resets). Signed tokens would avoid storing them; stored ones expire and stop working once used just the same. Setting the password spends the token and logs the user in.
- `web.base.url` is saved when an administrator logs in (the address the request came to, through `X-Forwarded-Host` and `X-Forwarded-Proto`), unless `web.base.url.freeze` is set.

The portal sign up, unregistered user reminders and the B2C invitation scope are not there.


General Settings ▸ Permissions holds the two choices of the sign-in page: Customer Account (`auth_signup.invitation_scope`, On invitation by default or Free sign up) and Password Reset (`auth_signup.reset_password`, on by default). `GET /api/v1/auth/signup_options` tells the sign-in page whether to show the reset link and Create one; with reset off, `/auth/reset_password` refuses. With free sign up, `POST /api/v1/auth/signup_free` (name, email, password of at least eight characters; five attempts an hour per address) creates a portal user of the main company and signs it in; the web client's `/signup` page asks for them.
## Screens

| Screen | URL | Menu |
|---|---|---|
| The chatter of contacts | `/crisol/contacts/5` | |
| Inbox | `/crisol/inbox` | The systray's messages |
| My Activities | `/crisol/my-activities[?model=res.partner]` | The systray's activity menu |
| Set or reset a password | `/reset-password[?token=…]` | The login page's Reset Password |
| Emails | `/crisol/emails` | Settings ▸ Technical ▸ Email ▸ Emails |
| Outgoing Mail Servers | `/crisol/mail-servers` | Settings ▸ Technical ▸ Email ▸ Outgoing Mail Servers |
| Email Templates | `/crisol/email-templates` | Settings ▸ Technical ▸ Email ▸ Email Templates |
| Messages, Subtypes, Tracking Values, Notifications, Followers | `/crisol/messages`, `/crisol/message-subtypes`, `/crisol/tracking-values`, `/crisol/notifications`, `/crisol/followers` | Settings ▸ Technical ▸ Discuss |
| Activity Overview, Activity Types | `/crisol/activity-overview`, `/crisol/activity-types` | Settings ▸ Technical ▸ Activities |

Like the rest of Technical, those menus show in developer mode; the menus keep the identifiers and sequences (`base.menu_email`, `mail.mail_menu_technical`, `mail.menu_mail_activities_section`...).

## Web client

`web/src/app/addons/mail/chatter/chatterPanel.ts` asks `mail_thread_data`; the form shows it only for models that inherit `mail.thread` (others have no chatter). The layout, in one row: Send message, Log note and Activity, then the paperclip and the followers (Follow or Unfollow, Add Followers, Edit subscription, remove); the planned activities (deadline in the color of their state, Mark Done with feedback, Edit and Cancel in the activity's popup form `mail.mail_activity_view_form_popup`); then the messages by day, discussions in a bubble, notes marked, tracked changes as old → new (field). The composer (`chatterComposer.ts`) sends with Ctrl+Enter, attaches files to the record, and suggests contacts after `@` (`mentionQuery.ts`). The systray's messages (`addons/mail/systray/inboxButton.ts`) and activity menu (`addons/mail/systray/activityMenu.ts`), in the order, are registered by the `mail` addon (`provideMail()`), so they show only while `mail` is installed. `display_notification` answers show as toasts.

## Tests

`modules/mail/tests/integration` (tracking, followers and subtypes, notifications by preference, mentions in notes, access through the record, the activity lifecycle and states, the inbox and activity menu, the mail queue with retries against an in-process SMTP catcher, templates), `modules/auth_signup/tests/integration` (invitation, signup, expired and spent tokens, reset by login), `modules/base/tests/integration/mail_server_test.rs` (Test Connection and SMTP failures), and the chatter's Vitest specs. `crisol-testkit`'s `SmtpCatcher` is a throwaway SMTP server on a local port: tests never send real email. Manually, any SMTP catcher works, e.g. `docker run -p 1025:1025 -p 8025:8025 axllent/mailpit` with an outgoing server on `127.0.0.1:1025`.
