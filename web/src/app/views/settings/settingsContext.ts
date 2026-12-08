import { Injectable, signal } from '@angular/core';

/** Shared by the nodes of one settings screen; provided by `SettingsFormView`. */
@Injectable()
export class SettingsContext {
  /** The search box: settings and blocks that do not match it hide, matches are highlighted. */
  readonly query = signal('');
}
