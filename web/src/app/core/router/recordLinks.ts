import { Injectable, inject } from '@angular/core';
import { ActionResolver } from './actionResolver';
import { CrisolUrl } from './crisolUrl';

@Injectable({ providedIn: 'root' })
export class RecordLinks {
  private readonly resolver = inject(ActionResolver);
  private readonly crisolUrl = inject(CrisolUrl);

  url(model: string, recordId: number): string | null {
    const action = this.resolver.byModel(model);
    return action ? this.crisolUrl.serialize([{ path: action.path, activeId: null, resId: recordId }]) : null;
  }
}
