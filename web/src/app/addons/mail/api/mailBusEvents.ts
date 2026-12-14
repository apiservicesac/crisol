import { Injectable, inject } from '@angular/core';
import { BusService } from '../../../core/bus/busService';
import { MailApi } from './mailApi';

@Injectable({ providedIn: 'root' })
export class MailBusEvents {
  static readonly threadUpdated = 'mail.thread/updated';
  static readonly inboxUpdated = 'mail.inbox/updated';
  static readonly activitiesUpdated = 'mail.activity/updated';

  private readonly bus = inject(BusService);
  private readonly mailApi = inject(MailApi);
  private listening = false;

  listen(): void {
    if (this.listening) {
      return;
    }
    this.listening = true;
    for (const type of [MailBusEvents.inboxUpdated, MailBusEvents.activitiesUpdated, MailBusEvents.threadUpdated]) {
      this.bus.on(type, () => void this.mailApi.refresh());
    }
  }

  watchRecord(model: string, recordId: number): () => void {
    this.listen();
    return this.bus.subscribe(`record:${model}:${recordId.toString()}`);
  }
}
