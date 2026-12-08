import { ServerJson } from '../api/serverJson';
import type { Domain } from '../api/types/domain';
import type { RecordValues } from '../api/types/recordValues';
import type { SearchContext } from '../api/types/searchContext';

/**
 * The `context` of an action, a button or a relational field, and what its keys mean, as Odoo reads them:
 * `default_<field>` values of new records, `search_default_<filter>`, `active_test`, the `active_id_field` and
 * `active_model_field` an action opened from a record filters on, and `dialog_size`.
 */
export class ActionContext {
  private static readonly defaultPrefix = 'default_';
  private static readonly searchDefaultPrefix = 'search_default_';

  constructor(readonly values: Readonly<Record<string, unknown>> = {}) {}

  /** The context an arch's `context` attribute evaluated to; empty when it is not a dict. */
  static of(evaluated: unknown): ActionContext {
    return new ActionContext(ServerJson.isRecordObject(evaluated) ? evaluated : {});
  }

  /** `default_<field>` entries, as the field values of a new record. */
  defaults(): RecordValues {
    const values: RecordValues = {};
    for (const [key, value] of Object.entries(this.values)) {
      const isFieldValue =
        typeof value === 'string' || typeof value === 'number' || typeof value === 'boolean' || value === null;
      if (key.startsWith(ActionContext.defaultPrefix) && isFieldValue) {
        values[key.slice(ActionContext.defaultPrefix.length)] = value;
      }
    }
    return values;
  }

  /** The context with these fields as `default_<field>` values. */
  withDefaults(values: RecordValues): ActionContext {
    const defaults: Record<string, unknown> = {};
    for (const [fieldName, value] of Object.entries(values)) {
      defaults[`${ActionContext.defaultPrefix}${fieldName}`] = value;
    }
    return new ActionContext({ ...this.values, ...defaults });
  }

  /** A bound wizard opened from a record gets it in the field `active_id_field` names. */
  withActiveId(activeId: number | null): ActionContext {
    const field = this.values['active_id_field'];
    return typeof field === 'string' && activeId !== null ? this.withDefaults({ [field]: activeId }) : this;
  }

  /**
   * Opened from a record, an action whose context names `active_model_field` and `active_id_field` lists only the
   * records pointing at it (the attachments of a contact).
   */
  activeDomain(record: { model: string; id: number } | null): Domain {
    const modelField = this.values['active_model_field'];
    const idField = this.values['active_id_field'];
    return record && typeof modelField === 'string' && typeof idField === 'string'
      ? [
          [modelField, '=', record.model],
          [idField, '=', record.id],
        ]
      : [];
  }

  /** The filters and groupings `search_default_<name>` turns on. */
  searchDefaults(): string[] {
    return Object.entries(this.values)
      .filter(([key, value]) => key.startsWith(ActionContext.searchDefaultPrefix) && Boolean(value))
      .map(([key]) => key.slice(ActionContext.searchDefaultPrefix.length));
  }

  /** What searches send: `active_test: false` (Odoo's Currencies) finds archived records too. */
  searchContext(): SearchContext {
    const activeTest = this.values['active_test'];
    return activeTest === false || activeTest === 0 ? { active_test: false } : {};
  }

  /** Odoo's `dialog_size`: the width of the dialog it opens in. */
  dialogSize(): string | null {
    const size = this.values['dialog_size'];
    return typeof size === 'string' ? size : null;
  }
}
