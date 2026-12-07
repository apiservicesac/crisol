import { Injectable, inject } from '@angular/core';
import { ActionResolver } from './actionResolver';
import { CrisolUrl } from './crisolUrl';

/** The URL of a record (`/crisol/contacts/5`) through the first action of its model the user may open. */
@Injectable({ providedIn: 'root' })
export class RecordLinks {
  private readonly resolver = inject(ActionResolver);
  private readonly crisolUrl = inject(CrisolUrl);

  url(model: string, recordId: number): string | null {
    const action = this.resolver.byModel(model);
    return action ? this.crisolUrl.serialize([{ path: action.path, activeId: null, resId: recordId }]) : null;
  }
}
