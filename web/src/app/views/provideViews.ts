import type { Provider } from '@angular/core';
import { FormDialogOpener } from '../core/actions/formDialogOpener';
import { FormDialogLauncher } from './dialogs/formDialogLauncher';
import { provideFormWidgets } from './form/widgets/provideFormWidgets';

/** What the views give core: the form dialog its actions open and the widgets of the form views. */
export function provideViews(): Provider[] {
  return [{ provide: FormDialogOpener, useClass: FormDialogLauncher }, provideFormWidgets()];
}
