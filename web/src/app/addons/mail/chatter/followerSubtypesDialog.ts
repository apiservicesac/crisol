import { DIALOG_DATA, DialogRef } from '@angular/cdk/dialog';
import { QueryKeys } from '../../../core/api/queryKeys';
import { ChangeDetectionStrategy, Component, inject, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { MailApi } from '../api/mailApi';
import type { ThreadFollower } from '../api/threadData';
import { Button } from '../../../design/button/button';
import { Checkbox } from '../../../design/checkbox/checkbox';
import { Dialog } from '../../../design/dialog/dialog';
import { Skeleton } from '../../../design/skeleton/skeleton';

/** Which follower to edit, on which record. */
export interface FollowerSubtypesRequest {
  model: string;
  recordId: number;
  follower: ThreadFollower;
}

/** Edit Subscription: what a follower is told of (Discussions, Activities, Note...); closes with the subtypes chosen. */
@Component({
  selector: 'crisol-follower-subtypes-dialog',
  imports: [Button, Checkbox, Dialog, Skeleton, TranslocoPipe],
  template: `
    <crisol-dialog size="sm" [title]="'mail.editSubscriptionOf' | transloco: { name: request.follower.name || '' }">
      @if (subtypes.isPending()) {
        @for (placeholder of [1, 2, 3]; track placeholder) {
          <crisol-skeleton class="my-2 h-4 w-1/2" />
        }
      } @else {
        <ul>
          @for (subtype of subtypes.data() ?? []; track subtype.id) {
            <li class="flex items-center gap-2 py-1.5">
              <crisol-checkbox
                [inputId]="'subtype-' + subtype.id"
                [checked]="chosen().has(subtype.id)"
                (checkedChange)="toggle(subtype.id, $event)"
              />
              <label class="text-base text-ink" [attr.for]="'subtype-' + subtype.id">{{ subtype.name }}</label>
            </li>
          }
        </ul>
      }
      <ng-container dialogActions>
        <button crisol-button type="button" variant="primary" (click)="dialogRef.close([...chosen()])">
          {{ 'mail.apply' | transloco }}
        </button>
        <button crisol-button type="button" (click)="dialogRef.close()">{{ 'common.cancel' | transloco }}</button>
      </ng-container>
    </crisol-dialog>
  `,
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class FollowerSubtypesDialog {
  private readonly mailApi = inject(MailApi);
  protected readonly request = inject<FollowerSubtypesRequest>(DIALOG_DATA);
  protected readonly dialogRef = inject<DialogRef<number[]>>(DialogRef);
  protected readonly chosen = signal(new Set<number>());
  protected readonly subtypes = injectQuery(() => ({
    queryKey: QueryKeys.recordQuery(
      this.request.model,
      'follower_subtypes',
      this.request.recordId,
      this.request.follower.id,
    ),
    queryFn: async () => {
      const subtypes = await this.mailApi.followerSubtypes(
        this.request.model,
        this.request.recordId,
        this.request.follower.id,
      );
      this.chosen.set(new Set(subtypes.filter((subtype) => subtype.followed).map((subtype) => subtype.id)));
      return subtypes;
    },
  }));

  protected toggle(subtypeId: number, checked: boolean): void {
    this.chosen.update((chosen) => {
      const next = new Set(chosen);
      if (checked) {
        next.add(subtypeId);
      } else {
        next.delete(subtypeId);
      }
      return next;
    });
  }
}
