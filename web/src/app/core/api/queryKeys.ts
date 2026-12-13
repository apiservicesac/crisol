export class QueryKeys {
  static session() {
    return ['session'] as const;
  }

  static navigation(developerMode: boolean) {
    return ['navigation', developerMode] as const;
  }

  static fields(model: string, language: string) {
    return ['fields', model, language] as const;
  }

  static view(model: string, viewType: string, viewXmlId: string | null, developerMode: boolean, language: string) {
    return ['view', model, viewType, viewXmlId, developerMode, language] as const;
  }

  static reports(model: string, ids: readonly number[]) {
    return ['reports', model, [...ids]] as const;
  }

  static serverActions(model: string, viewType: string) {
    return ['serverActions', model, viewType] as const;
  }

  static privileges() {
    return ['permissions', 'privileges'] as const;
  }

  static records(model: string) {
    return ['records', model] as const;
  }

  static recordQuery(model: string, kind: string, ...parameters: unknown[]) {
    return [...QueryKeys.records(model), kind, ...parameters] as const;
  }

  static mail() {
    return ['mail'] as const;
  }
}
