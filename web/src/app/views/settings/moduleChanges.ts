export interface ChangedModule {
  name: string;
  summary: string;
}

export interface ModuleChanges {
  install: ChangedModule[];
  uninstall: ChangedModule[];
}
