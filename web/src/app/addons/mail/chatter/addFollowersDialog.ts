import { DialogRef } from '@angular/cdk/dialog';
import { ChangeDetectionStrategy, Component, inject, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { RecordApi } from '../../../core/api/recordApi';
import type { NameSearchResult } from '../../../core/api/types/recordValues';
import { Button } from '../../../design/button/button';
import { Dialog } from '../../../design/dialog/dialog';
import { IconButton } from '../../../design/iconButton/iconButton';
import { Input } from '../../../design/input/input';

/** Add Followers: contacts searched by name, chosen as chips; closes with their ids. */
@Component({
  selector: 'crisol-add-followers-dialog',
  imports: [Button, Dialog, IconButton, Input, TranslocoPipe],
  templateUrl: './addFollowersDialog.html',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AddFollowersDialog {
  static readonly partnerModel = 'res.partner';

  private readonly recordApi = inject(RecordApi);
  protected readonly dialogRef = inject<DialogRef<number[]>>(DialogRef);
  protected readonly query = signal('');
  protected readonly chosen = signal<NameSearchResult[]>([]);
  protected readonly results = injectQuery(() => ({
    ...this.recordApi.nameSearchQuery(AddFollowersDialog.partnerModel, this.query()),
    enabled: this.query() !== '',
  }));

  protected add(partner: NameSearchResult): void {
    if (!this.chosen().some(([id]) => id === partner[0])) {
      this.chosen.update((chosen) => [...chosen, partner]);
    }
    this.query.set('');
  }

  protected removeChosen(partnerId: number): void {
    this.chosen.update((chosen) => chosen.filter(([id]) => id !== partnerId));
  }

  protected chosenIds(): number[] {
    return this.chosen().map(([id]) => id);
  }
}
