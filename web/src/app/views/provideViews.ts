import type { Provider } from '@angular/core';
import { FormDialogOpener } from '../core/actions/formDialogOpener';
import { RegistryTokens } from '../core/registry/registryTokens';
import { FormDialogLauncher } from './dialogs/formDialogLauncher';
import { ClientActionOpener } from '../core/actions/clientActionOpener';
import { ClientActionLauncher } from './dialogs/clientActionLauncher';
import { provideFormWidgets } from './form/widgets/provideFormWidgets';

export function provideViews(): Provider[] {
  return [
    { provide: FormDialogOpener, useClass: FormDialogLauncher },
    { provide: ClientActionOpener, useClass: ClientActionLauncher },
    provideFormWidgets(),
    RegistryTokens.provideViewTypes([
      {
        viewType: 'list',
        icon: 'list',
        label: 'views.list',
        load: () => import('./list/listCollectionView').then((loaded) => loaded.ListCollectionView),
      },
      {
        viewType: 'kanban',
        icon: 'kanban',
        label: 'views.kanban',
        load: () => import('./kanban/kanbanCollectionView').then((loaded) => loaded.KanbanCollectionView),
      },
      {
        viewType: 'calendar',
        icon: 'calendar',
        label: 'views.calendar',
        load: () => import('./calendar/calendarCollectionView').then((loaded) => loaded.CalendarCollectionView),
      },
      {
        viewType: 'pivot',
        icon: 'pivot',
        label: 'views.pivot',
        load: () => import('./pivot/pivotCollectionView').then((loaded) => loaded.PivotCollectionView),
      },
      {
        viewType: 'graph',
        icon: 'graph',
        label: 'views.graph',
        load: () => import('./graph/graphCollectionView').then((loaded) => loaded.GraphCollectionView),
      },
    ]),
  ];
}
