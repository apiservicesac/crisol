# 12 · Phone, SMS, sign-in security and enrichment

Phase 2.7 brings Odoo 19's `phone_validation`, `sms`, `auth_totp` and `auth_totp_mail` to Crisol, without Odoo's paid services (IAP): SMS go through a gateway the administrator configures, and Peruvian contacts are filled from a RUC/DNI lookup service in `l10n_pe`.

## Phone numbers (`phone_validation`)

`phone_validation` depends on `base` and `mail` and installs itself with them (Odoo's `auto_install`). Numbers are read with the metadata of Google's libphonenumber through the [`phonenumber`](https://crates.io/crates/phonenumber) crate.

`PhoneNumbers` (Odoo's `phone_parse` and `phone_format`):

| Call | Gives |
|---|---|
| `PhoneNumbers::parse(number, &country)` | the number, valid for its country; a national number is read for `country` (`PhoneCountry`: ISO code and calling code) |
| `PhoneNumbers::format(number, &country, PhoneFormat::International)` | `+51 987 654 321`; `E164` gives `+51987654321`, `National` `987 654 321` (numbers of another country stay international, as in Odoo), `Rfc3966` `tel:+51-987-654-321` |
| `PhoneNumbers::sanitize(number, &country)` | the E.164 form, or `None` |

A number that is too long or not valid and was typed with `00` or without `+` is read again as international (`0032 485 11 22 33`, `32485112233`). Errors carry Odoo's messages, translated from Odoo 19's wording: "Impossible number %s: not enough digits.", "Invalid number %s: probably incorrect prefix."…

`mail.thread.phone` is Odoo's mixin (an abstract model inheriting `mail.thread`), which contacts take:

- `phone_sanitized`: the record's `phone` in E.164, stored and indexed, computed for the record's `country_id`, else the current company's country (Odoo's `_phone_get_country`); empty when the number cannot be read.
- `phone_mobile_search` ("Phone Number"): searches the number however it was typed. The term loses spaces, dots, slashes, brackets and dashes, `00` becomes `+`, and it is looked for in `phone_sanitized` and in `phone` as written; fewer than 3 characters are refused with Odoo's message. Contacts' search view uses it instead of `phone`, as Odoo's.

When a contact form changes `phone` or `country_id`, the onchange method `onchange_phone_validation` writes the phone in the international format of its country (Odoo's `_onchange_phone_validation`); a number that cannot be read stays as typed. The `phone` widget (like `email` and `url`) asks the onchange when the input loses the focus, so the number is formatted once it is complete.

Odoo's phone blacklist (`phone.blacklist`, its mixin fields and wizard) is left out, as the email blacklist was in phase 2.6.
