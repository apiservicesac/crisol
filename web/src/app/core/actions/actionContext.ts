import { ServerJson } from '../api/serverJson';
import type { Domain } from '../api/types/domain';
import type { RecordValues } from '../api/types/recordValues';
import type { SearchContext } from '../api/types/searchContext';

export class ActionContext {
  private static readonly defaultPrefix = 'default_';
  private static readonly searchDefaultPrefix = 'search_default_';

  constructor(readonly values: Readonly<Record<string, unknown>> = {}) {}

  static of(evaluated: unknown): ActionContext {
    return new ActionContext(ServerJson.isRecordObject(evaluated) ? evaluated : {});
  }

  defaults(): RecordValues {
    const values: RecordValues = {};
    for (const [key, value] of Object.entries(this.values)) {
      const isFieldValue =
        typeof value === 'string' ||
        typeof value === 'number' ||
        typeof value === 'boolean' ||
        value === null ||
        (Array.isArray(value) && value.every((item) => typeof item === 'number'));
      if (key.startsWith(ActionContext.defaultPrefix) && isFieldValue) {
        values[key.slice(ActionContext.defaultPrefix.length)] = value;
      }
    }
    return values;
  }

  withDefaults(values: RecordValues): ActionContext {
    const defaults: Record<string, unknown> = {};
    for (const [fieldName, value] of Object.entries(values)) {
      defaults[`${ActionContext.defaultPrefix}${fieldName}`] = value;
    }
    return new ActionContext({ ...this.values, ...defaults });
  }

  withActiveId(activeId: number | null): ActionContext {
    return this.withActiveIds(activeId === null ? [] : [activeId]);
  }

  withActiveIds(activeIds: readonly number[]): ActionContext {
    const field = this.values['active_id_field'];
    const listField = this.values['active_ids_field'];
    const [first] = activeIds;
    const defaults: RecordValues = {};
    if (typeof field === 'string' && first !== undefined) {
      defaults[field] = first;
    }
    if (typeof listField === 'string' && activeIds.length > 0) {
      defaults[listField] = [...activeIds];
    }
    return Object.keys(defaults).length > 0 ? this.withDefaults(defaults) : this;
  }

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

  searchDefaults(): string[] {
    return Object.entries(this.values)
      .filter(([key, value]) => key.startsWith(ActionContext.searchDefaultPrefix) && Boolean(value))
      .map(([key]) => key.slice(ActionContext.searchDefaultPrefix.length));
  }

  searchContext(): SearchContext {
    const activeTest = this.values['active_test'];
    return activeTest === false || activeTest === 0 ? { active_test: false } : {};
  }

  dialogSize(): string | null {
    const size = this.values['dialog_size'];
    return typeof size === 'string' ? size : null;
  }
}
