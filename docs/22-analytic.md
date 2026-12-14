# 22 · Analytic accounting (`analytic`)

Installed by the apps that post costs and revenues; until then its screens live in Settings ▸ Technical ▸ Analytic Accounting.

- `account.analytic.plan` groups analytic accounts by what they follow: projects (the `analytic.analytic_plan_projects` plan comes with the module), departments, regions. Plans nest; `PlanHierarchy` keeps each plan's `complete_name` («Departments / Sales») and `root_id` whenever a name or a parent changes.
- A root plan is `optional`, `mandatory` or `unavailable` by default; `account.analytic.applicability` rules override that for a business domain (`general` here, invoices and bills once accounting extends the selection) and a company. `PlanApplicability::of` (also `get_applicability` on plans) picks the rule that matches the domain and, if it names one, the company.
- `account.analytic.account` belongs to a plan (and to its root, `root_plan_id`), optionally to a customer and a company, and has a chatter. Its `debit`, `credit` and `balance` add up its lines: positive amounts are credit, negative ones debit.
- `account.analytic.line` is a cost or a revenue on one account: description, date, amount in the company currency, quantity and unit, partner and user.
- `analytic.mixin` gives a model `analytic_distribution`, a json object from analytic account ids (several joined by a comma for one combination) to percentages: `{"12": 60, "13": 40}`. `DistributionCheck` refuses on every model with the field a value that is not such an object or that names a missing account; `DistributionCheck::require_mandatory_plans` is what posting documents call to require 100 % on every mandatory plan. `AnalyticDistribution` reads the shares and splits an amount between the accounts.
- `account.analytic.distribution.model` proposes a distribution for a partner, a contact tag and a company. `DistributionModels::distribution` (also `get_distribution`) walks the matching models in sequence and takes each one whose root plans are not covered yet, so a customer's project and the company's region combine.

The client's `analytic_distribution` widget shows the distribution as tags («Project North 60%») and edits it line by line: an account, its percentage and the total.

Users read everything; `analytic.group_analytic_accounting` and administrators manage it.
