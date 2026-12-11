import { Injectable, signal } from '@angular/core';

@Injectable()
export class SettingsContext {
  readonly query = signal('');
}
