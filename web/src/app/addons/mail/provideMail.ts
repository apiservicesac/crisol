import type { Provider } from '@angular/core';
import { ROUTES, type Routes } from '@angular/router';
import { RegistryTokens } from '../../core/registry/registryTokens';
import { ModuleGuard } from '../../core/session/moduleGuard';
import { sessionGuard } from '../../core/session/sessionGuard';

/**
 * The `mail` module's client: the chatter of `mail.thread` forms, the systray's activity menu and inbox bell, and the
 * Inbox and My Activities pages. Everything loads in its own chunk and only shows while `mail` is installed.
 * Registered before `provideRouter`, so its routes come before the action stack's.
 */
export function provideMail(): Provider[] {
  const module = 'mail';
  const routes: Routes = [
    {
      path: 'crisol/inbox',
      title: 'mail.inbox',
      canMatch: [ModuleGuard.installed(module)],
      canActivate: [sessionGuard],
      loadComponent: () => import('./inbox/inboxPage').then((loaded) => loaded.InboxPage),
    },
    {
      path: 'crisol/my-activities',
      title: 'mail.myActivities',
      canMatch: [ModuleGuard.installed(module)],
      canActivate: [sessionGuard],
      loadComponent: () => import('./myActivities/myActivitiesPage').then((loaded) => loaded.MyActivitiesPage),
    },
  ];
  return [
    { provide: ROUTES, multi: true, useValue: routes },
    RegistryTokens.provideSystrayItems([
      {
        name: 'mail.activities',
        sequence: 10,
        module,
        load: () => import('./systray/activityMenu').then((loaded) => loaded.ActivityMenu),
      },
      {
        name: 'mail.inbox',
        sequence: 20,
        module,
        load: () => import('./systray/inboxButton').then((loaded) => loaded.InboxButton),
      },
    ]),
    RegistryTokens.provideFormChatter({
      module,
      load: () => import('./chatter/chatterPanel').then((loaded) => loaded.ChatterPanel),
    }),
  ];
}
