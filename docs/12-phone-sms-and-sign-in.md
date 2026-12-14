# 12 · Phone, SMS, sign-in security and enrichment

Phase 2.7 brings the `phone_validation`, `sms`, `auth_totp` and `auth_totp_mail` to Crisol, without the paid services (IAP): SMS go through a gateway the administrator configures, and Peruvian contacts are filled from a RUC/DNI lookup service in `l10n_pe`.

## Phone numbers (`phone_validation`)

`phone_validation` depends on `base` and `mail` and installs itself with them. Numbers are read with the metadata of Google's libphonenumber through the [`phonenumber`](https://crates.io/crates/phonenumber) crate.

`PhoneNumbers`:

| Call | Gives |
|---|---|
| `PhoneNumbers::parse(number, &country)` | The number, valid for its country; a national number is read for `country` (`PhoneCountry`: ISO code and calling code) |
| `PhoneNumbers::format(number, &country, PhoneFormat::International)` | `+51 987 654 321`; `E164` gives `+51987654321`, `National` `987 654 321` (numbers of another country stay international), `Rfc3966` `tel:+51-987-654-321` |
| `PhoneNumbers::sanitize(number, &country)` | The E.164 form, or `None` |

A number that is too long or not valid and was typed with `00` or without `+` is read again as international (`0032 485 11 22 33`, `32485112233`). Errors carry the messages, translated from the wording: "Impossible number %s: not enough digits.", "Invalid number %s: probably incorrect prefix."…

`mail.thread.phone` is the mixin (an abstract model inheriting `mail.thread`), which contacts take:

- `phone_sanitized`: the record's `phone` in E.164, stored and indexed, computed for the record's `country_id`, else the current company's country; empty when the number cannot be read.
- `phone_mobile_search` ("Phone Number"): searches the number however it was typed. The term loses spaces, dots, slashes, brackets and dashes, `00` becomes `+`, and it is looked for in `phone_sanitized` and in `phone` as written; fewer than 3 characters are refused with the message. Contacts' search view uses it instead of `phone`.

When a contact form changes `phone` or `country_id`, the onchange method `onchange_phone_validation` writes the phone in the international format of its country; a number that cannot be read stays as typed. The `phone` widget (like `email` and `url`) asks the onchange when the input loses the focus, so the number is formatted once it is complete.

The phone blacklist (`phone.blacklist`, its mixin fields and wizard) is left out, as the email blacklist was in phase 2.6.

### Phone blacklist

`phone.blacklist` keeps numbers in E164 (`PhoneBlacklistNormalizer` sanitizes them with the company's country, refuses what is not a number, and the list is unique and archived instead of deleted). `mail.thread.phone` gives contacts `phone_sanitized_blacklisted`, and the contact form shows Blacklisted beside the phone, whose `phone_action_blacklist_remove` opens `phone.blacklist.remove`: Confirm archives the entry and notes the reason. Administrators keep the list in Settings ▸ Technical ▸ Phone / SMS ▸ Phone Blacklist. Automated SMS (the Send SMS server action) skip blacklisted numbers; a message written to a contact still goes out.

## SMS (`sms`)

`sms` depends on `base`, `mail` and `phone_validation` and installs itself with them. Crisol sends SMS through a gateway configured in General Settings ▸ Contacts ▸ Send SMS:

| Setting | Parameter | |
|---|---|---|
| SMS Provider | `sms.provider` | empty: messages fail with "Unregistered Account"; `log`: each message is a line of the server log and counts as sent (to try it out); `http`: the generic HTTP gateway |
| Gateway URL | `sms.http.url` | where each message is sent; `{{to}}` and `{{text}}` in it are replaced URL-encoded |
| Method | `sms.http.method` | `POST` (default) or `GET` |
| Authentication Header | `sms.http.auth_header` | one header line, `Authorization: Bearer <token>` or `X-Api-Key: <key>`; a `secret` setting: never read back into the form nor logged, and saving the form with it blank keeps it |
| Body Template | `sms.http.body` | The JSON body of a POST, `{"to": "{{to}}", "text": "{{text}}"}` by default; the placeholders are replaced JSON-escaped |

A 2xx answer means the gateway took the message; 429, 5xx, timeouts and connection failures are temporary; any other answer fails the message with the gateway's reply as its reason. The gateway is an interface (`SmsGateway`) with two implementations, `LogSmsGateway` and `HttpSmsGateway`; no vendor SDK is used. Requests go through `HttpClient` (`crisol-transport`), on `reqwest` (TLS by `rustls` against the Mozilla roots of `webpki-roots`, no redirects followed, 15 s timeout, 1 MiB answers), shared with the lookups of `l10n_pe`. Like SMTP, it only reaches public addresses (`EgressPolicy`): a gateway, lookup or mail server address that is or resolves to a loopback, private, link-local or otherwise reserved address is refused, checked on the resolved addresses right before connecting, so a database administrator cannot reach the host's network (local services, cloud metadata). `crisol serve --allow-private-egress` (`CRISOL_ALLOW_PRIVATE_EGRESS`) lifts it when those services live on a private network.

### Models

| Model | Holds |
|---|---|
| `sms.sms` | An outgoing SMS: `number` (E.164 when it could be read), `body`, `partner_id`, `mail_message_id`, `state`, `failure_type`, Crisol's `failure_reason`, `retry_count` and `scheduled_date`, `to_delete`. |
| `sms.template` | A message written once for a model: `name`, `model_id`, `body` (translatable, with `{{ object.field }}` placeholders rendered by `mail.template`'s renderer), `lang`. |
| `sms.composer` | The Send SMS dialog: on a record (`comment`) it sends to the number of a field of the record (`phone`), shown and editable, with the record's contact as recipient; with numbers (`numbers`) it only sends. Choosing a template renders its body for the record. The mass mode (SMS marketing) is left out. |
| `mail.message`, `mail.notification` | The `sms` message type and notification type, with the notification's `sms_number` and `sms_id_int`. |

### Sending

```
Send SMS (phone field, contact form) ──▶ sms.composer ──▶ SMS note in the chatter + sms.sms (outgoing) + SMS notification
                                                     └─▶ ir.cron.trigger ──▶ sms.process_queue job ──▶ gateway
                                                                                └─▶ Sent / retry / Error
```

- The phone widget of a contact has an SMS button (`options="{'enable_sms': True}"`, which `sms` adds to the contact form): it saves the record and calls `action_send_sms` (`{"number_field_name": "phone"}`, a method `sms` gives every `mail.thread` model), whose answer opens the dialog.
- Send (`action_send_sms` of the composer) needs write access to the record, as posting a message does. The gateway is protected from a stolen account: each user sends at most `sms.hourly_limit_per_user` SMS an hour (100 when unset, `0` for no limit; counted per user under a transaction advisory lock, `SmsSendingLimit`), and only administrators fill in `numbers` (a `crisol.field.access` entry, which another group's entry can widen), so other users send only to the records they may write. A number changed in the dialog is written back on the record. The message is logged as an SMS note (`message_type = sms`, Note subtype) whose body is the text; the contact gets an SMS notification instead of an email, and one `sms.sms` is queued (in error with "Missing Number" when there is none). Nothing leaves the server inside the request: creating SMS triggers "SMS: SMS Queue Manager" (`sms.ir_cron_sms_scheduler_action`, daily otherwise, the name), so the worker sends them within a second of the commit.
- `SmsQueue::process` sends the due queued messages (100 per run). Success: Sent, marked for deletion (`to_delete`), notification Sent. A temporary failure keeps it queued with `retry_count` + 1 and `scheduled_date` 5, 10… minutes later, up to `SmsQueue::RETRY` (a `RetryPolicy` of 3) attempts; then, or for any other failure, it is in error with its reason and its notification in exception.
- Retry (`action_set_outgoing`), Cancel (`action_set_canceled`) and Send Now (`send`) are the buttons of the SMS list and form. Base's daily auto-vacuum deletes the SMS marked for deletion (`sms.sms_gc`, the `_gc_device`); their notifications stay.

Administrators manage SMS and templates; internal users read templates and send SMS from their own dialogs.

### Delivery reports

Each `sms.sms` gets a random `uuid`, which the HTTP gateway's URL or body may carry as `{{id}}`. When the gateway accepts a message, `sms.tracker` links that uuid to its notification, so the report still finds it after the sent SMS is deleted. The gateway reports to `POST /api/v1/sms/status?token=<token>` with `{"statuses": [{"uuid": "…", "state": "delivered"}]}` (`SmsStatusRoute`): delivered (or sent) marks the notification Delivered; failed, undelivered, rejected, expired or error mark it Bounced with the state as its reason. The token is the settings' Delivery Report Token (`sms.status_token`), compared in constant time; without one every report is refused.

## Two-factor authentication (`auth_totp`)

`auth_totp` adds a code from an authenticator app (Google Authenticator, Authy, Microsoft Authenticator, FreeOTP…) after the password: TOTP (RFC 6238), HMAC-SHA1, 6 digits, a new code every 30 seconds, the codes of the 30 seconds before and after accepted. `Totp`, `Base32` (RFC 4648) and `TotpSecret` (160 random bits) are Crisol's own code over the `hmac` and `sha1` crates; the QR code is drawn as SVG by the `qrcode` crate.

| Model | Holds |
|---|---|
| `res.users` | `totp_secret` (sensitive: never read through the API), `totp_last_counter` (a code is used once), `totp_enabled` (stored, searchable: the users' search view has the Two-factor authentication Enabled and Disabled filters), `totp_trusted_device_ids`. |
| `auth_totp.wizard` | The activation dialog: a new `secret`, its `url` (`otpauth://totp/<issuer>:<login>?secret=…&issuer=…&algorithm=SHA1&digits=6&period=30`, the issuer being the host of `web.base.url`, else the company) and `qrcode` (an SVG `data:` URL shown by the `image_url` widget), and the `code` typed, never stored. |
| `auth_totp.device` | A trusted browser: its name ("Firefox on Linux"), user, the SHA-256 of the key its `td_id` cookie keeps and its expiration. |
| `auth.totp.rate.limit.log` | Each code check and code email, for the limit of five of each an hour per user. Attempts of one user and kind take a transaction advisory lock before counting, so concurrent requests cannot pass the limit together. |

- **Enable** (My Preferences ▸ Security ▸ Two-factor Authentication ▸ Enable 2FA, `action_totp_enable_wizard`): after the identity check, Two-Factor Authentication Activation shows the QR code, the key for apps that cannot scan it ("Cannot scan it?", with a copy button) and asks for the code; Enable Two-Factor Authentication (`enable`) checks it against the new secret, stores the secret and its counter, and closes the dialog with "2-Factor authentication is now enabled.". Only users enable their own.
- **Disable** (`action_totp_disable`, behind the identity check): users disable their own in My Preferences; administrators (Access Rights, `base.group_erp_manager`) disable anyone's from the user form's Security tab, which shows Enabled or Disabled, for a user who lost their phone. Their trusted browsers are forgotten too.
- **Login**: once enabled, the password opens a pending session and the login page asks for the code (`docs/03-api.md`, "Session"): "To login, enter below the six-digit authentication code provided by your Authenticator app.", with "Don't ask again on this device", which trusts the browser for `auth_totp.trusted_device_age` days (90 by default, the `TRUSTED_DEVICE_AGE_DAYS`). A wrong code, a code already used ("please use the latest 6-digit code") and the sixth try within an hour are refused; the session stays pending for 15 minutes. Cancel logs it out.
- A new password forgets the user's trusted browsers.

The login reaches `auth_totp` through its `TotpSecondFactor` (the module's `SecondFactorProvider`), which calls private methods of `res.users` (`mfa_type`, `mfa_trusted_device`, `mfa_prepare`; the route calls `mfa_check` and `mfa_trust_device`), overridable like any method: `auth_totp_mail` adds its email code through them.

### By email and enforced (`auth_totp_mail`)

`auth_totp_mail` adds:

- **Enforce two-factor authentication** in General Settings ▸ Permissions: Employees only (internal users) or All users (`auth_totp.policy`, the `employee_required` and `all_required`; ticking the box picks Employees only, an onchange method). Users the policy names who did not enable an authenticator app get a code by email at login (`totp_mail`): "Settings: 2Fa New Login" (`auth_totp_mail.mail_template_totp_mail_code`, sent at once) with the device, browser and address, the code valid for the hour, the login page offering Re-send email. The code is an HOTP of the hour keyed by an HMAC of the database secret (`database.secret`, created at first use) over the user's id, login and last login, so logging in spends it. Five emails and five tries an hour; an authenticator app, once enabled, wins over the email.
- **Security updates**: enabling or disabling the second factor queues "Security Update: 2FA Activated" or "… Deactivated" to the user (`auth_totp_mail.account_security_alert`, the security alert).
- **Invite to use 2FA** on the user form of a user without it, for Access Rights administrators (`action_totp_invite`): "Settings: 2Fa Invitation" (`auth_totp_mail.mail_template_totp_invite`, sent at once) links to the web client, where My Preferences ▸ Security has Enable 2FA. Binding the invitation and Disable to the users list as server actions is something Crisol does not have.

The alert of a new connection to an account with 2FA from an untrusted device is left out.

## Passkeys (`auth_passkey`): pending

the `auth_passkey` (WebAuthn passkeys registered in My Preferences ▸ Security and a "Log in with a passkey" button) is not in this phase. The reference Rust implementation, [`webauthn-rs`](https://crates.io/crates/webauthn-rs) 0.6.2 (kanidm, MPL-2.0, maintained, no RustSec advisory), now builds on `crypto-glue` (2024, two maintainers) and through it on some forty RustCrypto crates, among them a release candidate of `rsa` (`0.10.0-rc`) and a second major version of `argon2` and `base64`: too much code and risk in the sign-in path for a feature the login already secures with TOTP. Passkeys wait for that stack to settle (a stable `rsa` 0.10) or for a smaller vetted verifier; the login's second step (`SecondFactor`) and the identity check are where they will plug in.

## Contact enrichment from SUNAT/RENIEC (`l10n_pe`)

Contacts are not filled by a paid autocomplete service. In Peru, `l10n_pe` asks the company's own SUNAT/RENIEC query service instead, configured in General Settings ▸ Peru ▸ RUC/DNI Lookup:

| Setting | Parameter | |
|---|---|---|
| RUC/DNI Lookup Service | `l10n_pe.lookup_url` | The service's address, e.g. `https://api-sunat.example.com`; empty: the lookup is off and its button hidden |
| API Key | `l10n_pe.lookup_api_key` | sent in `X-API-Key`; a `secret` setting: never read back into the form nor logged, and saving the form with it blank keeps it |

The contract is the one of the SUNAT Query API the company runs (its OpenAPI document): `POST {url}/api/v1/ruc` `{"ruc": "20100070970"}` and `POST {url}/api/v1/dni` `{"dni": "71858088"}`, answering `{"status": "success", "message", "data": {..}}`. The RUC's `data` is SUNAT's taxpayer registry (`desRazonSocial`, `desDireccion`, `ubigeo.codUbigeo`, `codEstado`, `codDomHabido`, also under `datosContribuyente` as `/api/v1/ruc-full` answers); the DNI's is `fullName`, `firstName`, `paternalSurname`, `maternalSurname`, `address`. `TaxpayerRecord` reads it tolerantly: plain names (`name`, `address`, `ubigeo` as text, `state`, `condition`) work too, `-` counts as empty, and SUNAT's status and condition codes become their names (`00` ACTIVO, HABIDO…). A 404, `"status"` other than `success` or a `data` without a name or address is "No taxpayer was found for …"; any other failure shows the service's reason.

On the contact form, the Tax ID (RUC) field gets **Look up RUC/DNI** (the `char_lookup` widget calling `res.partner.l10n_pe_lookup` with `{"number"}`), shown while `l10n_pe_lookup_enabled` (a service is configured) holds. A RUC of 11 digits fills a company: name, tax ID, street, ZIP (the ubigeo, as SUNAT's electronic invoices use it), Peru, the department whose INEI code begins the ubigeo, SUNAT Status (`l10n_pe_taxpayer_state`) and Domicile Condition (`l10n_pe_domicile_condition`); a DNI of 8 digits fills a person's name and address. Nothing is saved until the user saves the form. Province and district wait for the Peru districts of phase 2.2. Tests answer from a local stand-in of the service; they never query SUNAT.

## Screens

| Screen | URL | Menu |
|---|---|---|
| SMS (Send Now, Retry, Cancel) | `/crisol/sms` | Settings ▸ Technical ▸ Phone / SMS ▸ SMS |
| SMS Templates | `/crisol/sms-templates` | Settings ▸ Technical ▸ Phone / SMS ▸ SMS Templates |
| Send SMS to numbers | `/crisol/send-sms` (a dialog) | |
| SMS provider | `/crisol/settings` | General Settings ▸ Contacts ▸ Send SMS |
| Two-factor authentication | My Preferences ▸ Security (the user menu), the user form's Security tab | |
| Enforce two-factor authentication | `/crisol/settings` | General Settings ▸ Permissions |
| RUC/DNI lookup service | `/crisol/settings` | General Settings ▸ Peru |
| Login's second step | `/login` | |

Like the rest of Technical, the SMS menus show in developer mode.

## Tests

`modules/phone_validation/tests/integration` (formats, the errors, crafted inputs, sanitized numbers per country, the onchange, the search), `modules/sms/tests/integration` (the gateway's requests, the composer and templates, the queue against a local stand-in gateway with retries, refusals, no provider and the log provider), `modules/auth_totp/tests/integration` (RFC 4226 and 6238 vectors, base32, the provisioning URL and QR code, activation, reused codes, rate limits, trusted browsers, disabling), `modules/auth_totp_mail/tests/integration` (the policy, the email code against an SMTP catcher, its limit, the security emails, the invitation, the setting's onchange), `crates/crisol-server/tests/integration/second_factor_test.rs` (the two-step login over HTTP with a test module), `modules/l10n_pe/tests/integration` (RUC and DNI against a local stand-in service), `modules/base/tests/integration/http_client_test.rs`, and the Vitest specs of the login's second step and the `phone`, `image_url` and `char_lookup` widgets.
