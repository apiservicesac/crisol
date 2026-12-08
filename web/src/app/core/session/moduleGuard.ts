import { inject } from '@angular/core';
import type { CanMatchFn } from '@angular/router';
import { SessionStore } from './sessionStore';

/** Routes of an addon match only while its server module is installed; otherwise the URL is not found. */
export class ModuleGuard {
  static installed(module: string): CanMatchFn {
    return async () => {
      const session = await inject(SessionStore).ensureSession();
      return session?.modules.includes(module) ?? false;
    };
  }
}
