import type { Provider } from '@angular/core';
import { ROUTES, type Routes } from '@angular/router';
import { ModuleGuard } from '../../core/session/moduleGuard';
import { sessionGuard } from '../../core/session/sessionGuard';

export function providePortal(): Provider[] {
  const routes: Routes = [
    {
      path: 'my',
      title: 'portal.myAccount',
      canMatch: [ModuleGuard.installed('portal')],
      canActivate: [sessionGuard],
      loadComponent: () => import('./myAccountPage').then((loaded) => loaded.MyAccountPage),
    },
  ];
  return [{ provide: ROUTES, multi: true, useValue: routes }];
}
