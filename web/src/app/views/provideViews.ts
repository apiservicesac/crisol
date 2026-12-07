import type { Provider } from '@angular/core';
import { FormDialogOpener } from '../core/actions/formDialogOpener';
import { FormDialogLauncher } from './dialogs/formDialogLauncher';

/** What the views give core: the form dialog its actions open. */
export function provideViews(): Provider[] {
  return [{ provide: FormDialogOpener, useClass: FormDialogLauncher }];
}
