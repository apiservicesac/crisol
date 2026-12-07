import { Dialog } from '@angular/cdk/dialog';
import { ChangeDetectionStrategy, Component, inject, input, signal } from '@angular/core';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { firstValueFrom } from 'rxjs';
import { ContentUrls } from '../../core/api/contentUrls';
import { ErrorDescriber } from '../../core/api/errorDescriber';
import { MailApi } from '../../core/api/mailApi';
import type { ThreadFollower } from '../../core/api/types/threadData';
import { Avatar } from '../../design/avatar/avatar';
import { Button } from '../../design/button/button';
import { Icon } from '../../design/icon/icon';
import { IconButton } from '../../design/iconButton/iconButton';
import { ToastStore } from '../../core/feedback/toastStore';
import { AddFollowersDialog } from './addFollowersDialog';
import { FollowerSubtypesDialog, type FollowerSubtypesRequest } from './followerSubtypesDialog';

/**
 * The followers of the chatter header, as Odoo's: their count opening the list (Add Followers, and each follower's
 * subtypes and removal for those who may change them), and the user's Follow / Following button.
 */
@Component({
  selector: 'crisol-followers-menu',
  imports: [Avatar, Button, Icon, IconButton, TranslocoPipe],
  templateUrl: './followersMenu.html',
  host: { class: 'flex items-center gap-1' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class FollowersMenu {
  static readonly partnerModel = 'res.partner';

  private readonly mailApi = inject(MailApi);
  private readonly dialog = inject(Dialog);
  private readonly contentUrls = inject(ContentUrls);
  private readonly transloco = inject(TranslocoService);
  private readonly toastStore = inject(ToastStore);
  private readonly errorDescriber = inject(ErrorDescriber);

  readonly model = input.required<string>();
  readonly recordId = input.required<number>();
  readonly followers = input.required<ThreadFollower[]>();
  readonly isFollower = input(false);
  readonly canWrite = input(false);
  /** The user's own contact. */
  readonly partnerId = input<number | null>(null);

  protected readonly open = signal(false);

  protected avatar(partnerId: number): string {
    return this.contentUrls.image(FollowersMenu.partnerModel, partnerId, 'image_128', 128);
  }

  protected async toggleFollow(): Promise<void> {
    const partnerId = this.partnerId();
    if (partnerId === null) {
      return;
    }
    await this.run(() =>
      this.isFollower()
        ? this.mailApi.unsubscribe(this.model(), this.recordId(), [partnerId])
        : this.mailApi.subscribe(this.model(), this.recordId(), [partnerId]),
    );
  }

  protected async addFollowers(): Promise<void> {
    this.open.set(false);
    const reference = this.dialog.open<number[]>(AddFollowersDialog, {
      ariaLabel: this.transloco.translate('mail.addFollowers'),
      backdropClass: 'bg-overlay',
    });
    const partnerIds = await firstValueFrom(reference.closed);
    if (partnerIds && partnerIds.length > 0) {
      await this.run(() => this.mailApi.subscribe(this.model(), this.recordId(), partnerIds));
    }
  }

  protected async editSubtypes(follower: ThreadFollower): Promise<void> {
    this.open.set(false);
    const request: FollowerSubtypesRequest = { model: this.model(), recordId: this.recordId(), follower };
    const reference = this.dialog.open<number[], FollowerSubtypesRequest>(FollowerSubtypesDialog, {
      data: request,
      ariaLabel: this.transloco.translate('mail.editSubscription'),
      backdropClass: 'bg-overlay',
    });
    const subtypeIds = await firstValueFrom(reference.closed);
    if (subtypeIds) {
      await this.run(() => this.mailApi.subscribe(this.model(), this.recordId(), [follower.partner_id], subtypeIds));
    }
  }

  protected async remove(partnerId: number): Promise<void> {
    await this.run(() => this.mailApi.unsubscribe(this.model(), this.recordId(), [partnerId]));
  }

  private async run(change: () => Promise<void>): Promise<void> {
    try {
      await change();
    } catch (error) {
      this.toastStore.show('danger', this.errorDescriber.describe(error));
    }
  }
}
