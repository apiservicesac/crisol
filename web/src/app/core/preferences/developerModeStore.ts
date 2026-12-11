import { Injectable, signal } from '@angular/core';

@Injectable({ providedIn: 'root' })
export class DeveloperModeStore {
  static readonly storageKey = 'crisol.developerMode';
  static readonly header = 'X-Crisol-Debug';
  static readonly headerValue = '1';
  readonly enabled = signal(localStorage.getItem(DeveloperModeStore.storageKey) === 'true');

  set(enabled: boolean): void {
    localStorage.setItem(DeveloperModeStore.storageKey, String(enabled));
    this.enabled.set(enabled);
  }
}
