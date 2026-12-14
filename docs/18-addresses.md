# 18 · Extended addresses (`base_address_extended`)

Not installed by default (a localization that needs it depends on it). It adds:

- `res.city`: cities with their ZIP code, country and state (Settings ▸ Technical ▸ Localization ▸ Cities; contact managers edit them, users read them).
- On countries, `street_format` (`%(street_name)s %(street_number)s/%(street_number2)s` when empty) and `enforce_cities`.
- On contacts (and so companies), `street_name`, `street_number` and `street_number2`, stored and computed from `street` with the format of the contact's country (`StreetFormat::parse`: the street name runs up to the last separator followed by a number), and `city_id`.

Editing the parts in the form writes `street` back (`onchange_street_parts`, `StreetFormat::compose`, which drops the separators of empty parts), and choosing a city fills the city name, ZIP code, state and country (`onchange_city_id`). `StreetFieldsProcessor` rewrites the contact form's address block: the three street parts replace the street on one line, and when the company's country enforces cities, `city_id` (limited to the country's cities) replaces the city name.
