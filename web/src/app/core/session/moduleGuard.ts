import { inject } from '@angular/core';
import type { CanMatchFn } from '@angular/router';
import { SessionStore } from './sessionStore';

export class ModuleGuard {
  static installed(module: string): CanMatchFn {
    return async () => {
      const session = await inject(SessionStore).ensureSession();
      return session?.modules.includes(module) ?? false;
    };
  }
}
