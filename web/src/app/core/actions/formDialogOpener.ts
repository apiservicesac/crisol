import type { FormDialogRequest } from './formDialogRequest';

export abstract class FormDialogOpener {
  abstract open(request: FormDialogRequest, keepOnNavigation: boolean): Promise<unknown>;
}
