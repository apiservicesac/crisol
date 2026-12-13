# Server actions

A server action (`ir.actions.server`) is work an administrator sets up in the
database and users run from the **Actions** menu of a list or a form. It needs
no code: a type and a few fields describe what happens.

## Types

| Type | Module | What it does on each record |
| --- | --- | --- |
| Update Record (`object_write`) | base | Writes `value` into `update_field_id` |
| Create Record (`object_create`) | base | Creates a `crud_model_id` record named `value` |
| Duplicate Record (`object_copy`) | base | Copies the `resource_id` record of `crud_model_id` |
| Send Webhook Notification (`webhook`) | base | POSTs the record as JSON to `webhook_url` |
| Multi Actions (`multi`) | base | Runs `child_ids` in sequence |
| Create Activity (`next_activity`) | mail | Schedules an activity due in `activity_date_deadline_range` days, weeks or months, for `activity_user_id` or the user in `activity_user_field_name` |
| Send Email (`mail_post`) | mail | Renders `template_id`: queues an email, or posts a message or a note on the record (`mail_post_method`) |
| Add Followers (`followers`) | mail | Adds `partner_ids` to the followers |
| Remove Followers (`remove_followers`) | mail | Removes `partner_ids` from the followers |
| Send SMS (`sms`) | sms | Renders `sms_template_id` and sends it to the record's phone, logs it on the record, or only logs it (`sms_method`) |

The value of an update is read for the field type: text fields take the text
as it is, the others read it as JSON (`42`, `true`, `[1, 2]`), and a blank value
clears the field.

Create and Duplicate may fill `link_field_id`, a field of the model the action
runs on: a many2one points at the new record, a many2many adds it, and a
one2many sets its inverse to the first record.

A webhook sends `_action`, `_id`, `_model` and the fields of
`webhook_field_ids`, one request per record. Requests follow the egress policy
of the HTTP client; a failed request is logged and does not stop the action.

## The Actions menu

`binding_model_id` puts an action in the Actions menu of a model; the **Create
Contextual Action** and **Remove Contextual Action** buttons set and clear it.
`binding_view_types` limits the menu to lists, forms or both, and `group_ids`
to members of the groups.

`GET /api/v1/server-actions?model=res.partner&view_type=list` lists what the
menu of a view shows, in sequence: `[{ "id": 7, "xml_id": "base.my_action",
"name": "Move to Cusco" }]`. Without `view_type` it lists every bound action;
a user who may not read the model gets none.

## Running

`call/run` on the action runs it, with `active_model` and `active_ids`:

```json
POST /api/v1/models/ir.actions.server/call/run
{ "ids": [7], "arguments": { "active_model": "res.partner", "active_ids": [12, 13] } }
```

The action runs with the rights of the user: what the user may not write, the
action may not write either. It refuses users outside `group_ids` and records
of another model. The answer is the action the client opens next, or `false`.

## More types from modules

A module adds a type in two steps: it extends the `state` selection of
`ir.actions.server` (with its own fields), and registers a handler:

```rust
impl ServerActionHandler for PostMessageHandler {
    fn state(&self) -> &'static str {
        "mail_post"
    }

    fn run<'a>(
        &'a self,
        environment: &'a mut Environment,
        action: &'a FieldValues,
        model: &'a str,
        ids: &'a [i64],
    ) -> BoxFuture<'a, Result<Option<Json>, OrmError>> {
        Box::pin(Self::post(environment, action, model, ids))
    }
}

ServerActionHandlers::register(registry, PostMessageHandler);
```

A type whose module is not installed refuses to run with a clear message.
