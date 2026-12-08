/**
 * Every query key of the client. Whatever reads records of a model starts with `records` and the model, so one
 * invalidation after a write (`RecordMutations`) refreshes lists, forms, breadcrumb names, tags and chatters alike.
 */
export class QueryKeys {
  static session() {
    return ['session'] as const;
  }

  static menus(developerMode: boolean) {
    return ['menus', developerMode] as const;
  }

  static actions() {
    return ['actions'] as const;
  }

  /** Field labels come in the user's language. */
  static fields(model: string, language: string) {
    return ['fields', model, language] as const;
  }

  /** Views come in the user's language, with the Technical Features elements in developer mode. */
  static view(model: string, viewType: string, viewXmlId: string | null, developerMode: boolean, language: string) {
    return ['view', model, viewType, viewXmlId, developerMode, language] as const;
  }

  static reports(model: string, ids: readonly number[]) {
    return ['reports', model, [...ids]] as const;
  }

  static privileges() {
    return ['permissions', 'privileges'] as const;
  }

  /** The prefix of everything read from a model's records. */
  static records(model: string) {
    return ['records', model] as const;
  }

  static recordQuery(model: string, kind: string, ...parameters: unknown[]) {
    return [...QueryKeys.records(model), kind, ...parameters] as const;
  }

  /** The prefix of the `mail` module's inbox and activity menu. */
  static mail() {
    return ['mail'] as const;
  }
}
