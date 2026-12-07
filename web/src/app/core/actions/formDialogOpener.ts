import type { FormDialogRequest } from './formDialogRequest';

/**
 * Opens a form in a dialog and resolves to what it closed with (null when dismissed). Core runs actions but draws no
 * view: the views provide the dialog (`provideViews`), so nothing in core imports a form.
 */
export abstract class FormDialogOpener {
  /** `keepOnNavigation`: the dialog stays while the page behind it changes (a wizard of the menus). */
  abstract open(request: FormDialogRequest, keepOnNavigation: boolean): Promise<unknown>;
}
