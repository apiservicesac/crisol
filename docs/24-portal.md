# 24 · Customer portal (`portal`)

Customers sign in to a portal of their own instead of the backend, and documents are shared with anyone by a link.

- **Portal users** are users in `base.group_portal` only. The client sends every user who is not internal (`base.group_user`) from the backend to `/my`, the *My account* page: the user's contact details (name, email, phone, tax ID, street, city, ZIP, country), saved through `portal.account` (`get_details`, `save_details`), which only ever touches the signed-in user's own contact. Portal users who sign up by themselves (`auth_signup`) land there too.
- **Grant portal access** (Actions menu of contacts) opens `portal.wizard` with the selected contacts. *Grant Access* creates a portal user per contact (its email is the login; archived portal users come back) and emails the invitation to set a password; contacts without a valid email or that are already internal users are refused. *Revoke Access* archives their portal users and *Re-Invite* sends the invitation again.
- **`portal.mixin`** gives a document model an `access_token` and an `access_url` (`/portal/document/<model>/<id>`). `PortalAccess::share_url` (also `get_share_url`) creates the token once and builds the link; `PortalAccess::grants` compares tokens in constant time. `portal.share` emails the link with a note to the chosen contacts (template `portal.portal_share_template`).
- **`GET /portal/document/{model}/{id}?access_token=`** opens a shared document without signing in: with the right token it answers the first report of the model as PDF (HTML when the server has no PDF engine); any other token, or a model without the mixin, answers *not found*. It is rate limited by address.

The apps that come next (invoices, quotations, purchase orders) inherit `portal.mixin` and add their documents to *My account*.
