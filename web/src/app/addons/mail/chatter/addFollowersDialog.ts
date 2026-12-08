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
  template: `
    <crisol-dialog [title]="'mail.addFollowers' | transloco">
      <input
        #search
        crisolInput
        type="search"
        cdkFocusInitial
        [placeholder]="'mail.searchContacts' | transloco"
        [attr.aria-label]="'mail.searchContacts' | transloco"
        [value]="query()"
        (input)="query.set(search.value)"
      />
      @if (query() !== '') {
        <ul class="mt-1 max-h-48 overflow-y-auto" [attr.aria-label]="'mail.searchContacts' | transloco">
          @for (partner of results.data() ?? []; track partner[0]) {
            <li>
              <button
                type="button"
                class="w-full rounded-sm px-2 py-1.5 text-left text-base text-ink hover:bg-sunken"
                (click)="add(partner)"
              >
                {{ partner[1] }}
              </button>
            </li>
          }
        </ul>
      }
      @if (chosen().length > 0) {
        <ul class="mt-3 flex flex-wrap gap-1.5">
          @for (partner of chosen(); track partner[0]) {
            <li class="inline-flex items-center gap-1 rounded-md bg-accent-soft py-0.5 pr-0.5 pl-2 text-sm text-ink">
              {{ partner[1] }}
              <button
                crisol-icon-button
                type="button"
                icon="close"
                variant="ghost"
                size="sm"
                [iconSize]="12"
                [label]="'mail.removeFollower' | transloco"
                (click)="removeChosen(partner[0])"
              ></button>
            </li>
          }
        </ul>
      }
      <ng-container dialogActions>
        <button crisol-button type="button" (click)="dialogRef.close()">{{ 'common.cancel' | transloco }}</button>
        <button
          crisol-button
          type="button"
          variant="primary"
          [disabled]="chosen().length === 0"
          (click)="dialogRef.close(chosenIds())"
        >
          {{ 'mail.addFollowersConfirm' | transloco }}
        </button>
      </ng-container>
    </crisol-dialog>
  `,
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
