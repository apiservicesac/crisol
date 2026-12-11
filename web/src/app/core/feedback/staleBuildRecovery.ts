import { DOCUMENT } from '@angular/common';
import { Injectable, inject } from '@angular/core';

@Injectable({ providedIn: 'root' })
export class StaleBuildRecovery {
  static readonly storageKey = 'crisol.staleBuildReloadAt';
  static readonly retryWindowMs = 30_000;
  // The messages of Chromium, Firefox and Safari.
  static readonly failedImport =
    /Failed to fetch dynamically imported module|error loading dynamically imported module|Importing a module script failed/i;

  private readonly document = inject(DOCUMENT);

  recover(error: unknown): boolean {
    if (!StaleBuildRecovery.failedImport.test(StaleBuildRecovery.messageOf(error))) {
      return false;
    }
    const storage = this.document.defaultView?.sessionStorage;
    const now = Date.now();
    const lastAttempt = Number(storage?.getItem(StaleBuildRecovery.storageKey) ?? 0);
    if (now - lastAttempt < StaleBuildRecovery.retryWindowMs) {
      return false;
    }
    storage?.setItem(StaleBuildRecovery.storageKey, String(now));
    this.document.location.reload();
    return true;
  }

  private static messageOf(error: unknown): string {
    if (error instanceof Error) {
      return `${error.message} ${StaleBuildRecovery.messageOf(error.cause)}`;
    }
    if (typeof error === 'object' && error !== null && 'rejection' in error) {
      return StaleBuildRecovery.messageOf(error.rejection);
    }
    return typeof error === 'string' ? error : '';
  }
}
