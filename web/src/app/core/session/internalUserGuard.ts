import { inject } from '@angular/core';
import { Router, type CanActivateFn } from '@angular/router';
import { SessionStore } from './sessionStore';

export const internalUserGuard: CanActivateFn = async (_route, state) => {
  const router = inject(Router);
  const sessionStore = inject(SessionStore);
  const session = await sessionStore.ensureSession();
  if (session === null) {
    return router.createUrlTree(['/login'], { queryParams: { redirect: state.url } });
  }
  return sessionStore.isInternal() ? true : router.createUrlTree([SessionStore.externalHome]);
};
