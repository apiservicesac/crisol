import type { Provider } from '@angular/core';
import { FormDialogOpener } from '../core/actions/formDialogOpener';
import { RegistryTokens } from '../core/registry/registryTokens';
import { FormDialogLauncher } from './dialogs/formDialogLauncher';
import { provideFormWidgets } from './form/widgets/provideFormWidgets';

/** What the views give core: the form dialog its actions open, the widgets of the form views and the list and kanban. */
export function provideViews(): Provider[] {
  return [
    { provide: FormDialogOpener, useClass: FormDialogLauncher },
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
    ]),
  ];
}
