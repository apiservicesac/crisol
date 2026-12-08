import { ChangeDetectionStrategy, Component, inject, input, signal } from '@angular/core';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { ContentUrls } from '../../core/api/contentUrls';
import { ErrorReporter } from '../../core/feedback/errorReporter';
import { MailApi } from '../../core/api/mailApi';
import type { ThreadFollower } from '../../core/api/types/threadData';
import { Avatar } from '../../design/avatar/avatar';
import { Button } from '../../design/button/button';
import { DialogService } from '../../design/dialog/dialogService';
import { Icon } from '../../design/icon/icon';
import { IconButton } from '../../design/iconButton/iconButton';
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
  private readonly dialogs = inject(DialogService);
  private readonly contentUrls = inject(ContentUrls);
  private readonly transloco = inject(TranslocoService);
  private readonly errorReporter = inject(ErrorReporter);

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
    await this.errorReporter.attempt(() =>
      this.isFollower()
        ? this.mailApi.unsubscribe(this.model(), this.recordId(), [partnerId])
        : this.mailApi.subscribe(this.model(), this.recordId(), [partnerId]),
    );
  }

  protected async addFollowers(): Promise<void> {
    this.open.set(false);
    const partnerIds = await this.dialogs.open<number[]>(AddFollowersDialog, {
      label: this.transloco.translate('mail.addFollowers'),
    });
    if (partnerIds && partnerIds.length > 0) {
      await this.errorReporter.attempt(() => this.mailApi.subscribe(this.model(), this.recordId(), partnerIds));
    }
  }

  protected async editSubtypes(follower: ThreadFollower): Promise<void> {
    this.open.set(false);
    const request: FollowerSubtypesRequest = { model: this.model(), recordId: this.recordId(), follower };
    const subtypeIds = await this.dialogs.open<number[], FollowerSubtypesRequest>(FollowerSubtypesDialog, {
      label: this.transloco.translate('mail.editSubscription'),
      data: request,
    });
    if (subtypeIds) {
      await this.errorReporter.attempt(() =>
        this.mailApi.subscribe(this.model(), this.recordId(), [follower.partner_id], subtypeIds),
      );
    }
  }

  protected async remove(partnerId: number): Promise<void> {
    await this.errorReporter.attempt(() => this.mailApi.unsubscribe(this.model(), this.recordId(), [partnerId]));
  }
}
