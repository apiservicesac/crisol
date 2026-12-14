import type { Provider } from '@angular/core';
import { ROUTES, type Routes } from '@angular/router';
import { RegistryTokens } from '../../core/registry/registryTokens';
import { ModuleGuard } from '../../core/session/moduleGuard';
import { sessionGuard } from '../../core/session/sessionGuard';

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
        sequence: 20,
        module,
        load: () => import('./systray/activityMenu').then((loaded) => loaded.ActivityMenu),
      },
      {
        name: 'mail.inbox',
        sequence: 25,
        module,
        load: () => import('./systray/messagesMenu').then((loaded) => loaded.MessagesMenu),
      },
    ]),
    RegistryTokens.provideViewTypes([
      {
        viewType: 'activity',
        icon: 'activity',
        label: 'views.activity',
        module,
        load: () => import('./activityView/activityCollectionView').then((loaded) => loaded.ActivityCollectionView),
      },
    ]),
    RegistryTokens.provideClientActions([
      {
        tag: 'mail_template_preview',
        label: 'mail.templatePreview',
        module,
        load: () => import('./templates/templatePreviewDialog').then((loaded) => loaded.TemplatePreviewDialog),
      },
    ]),
    RegistryTokens.provideFormChatter({
      module,
      load: () => import('./chatter/chatterPanel').then((loaded) => loaded.ChatterPanel),
    }),
  ];
}
