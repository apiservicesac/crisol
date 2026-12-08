import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { Router } from '@angular/router';
import { TranslocoPipe } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { RecordApi } from '../../../core/api/recordApi';
import type { Domain } from '../../../core/api/types/domain';
import { Icon } from '../../../design/icon/icon';
import { ActionResolver } from '../../../core/router/actionResolver';
import { ActionStack } from '../../../core/router/actionStack';
import { CrisolUrl } from '../../../core/router/crisolUrl';
import type { ResolvedStackEntry } from '../../../core/router/resolvedStackEntry';

/**
 * The paperclip of the chatter header, as Odoo's: how many files and links a saved record has, opening their list
 * nested under the record (`/crisol/contacts/5/attachments`). Hidden when the user may not open attachments.
 */
@Component({
  selector: 'crisol-attachments-button',
  imports: [Icon, TranslocoPipe],
  template: `
    @if (available()) {
      <button
        type="button"
        class="inline-flex h-7 items-center gap-0.75 rounded-md px-1.5 text-sm text-muted hover:bg-hover hover:text-ink"
        [attr.aria-label]="'files.attachments' | transloco"
        [attr.title]="'files.attachments' | transloco"
        (click)="open()"
      >
        <crisol-icon name="paperclip" [size]="16" />
        <span>{{ countQuery.data() ?? '' }}</span>
      </button>
    }
  `,
  host: { class: 'contents' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AttachmentsButton {
  static readonly actionPath = 'attachments';
  static readonly model = 'ir.attachment';

  private readonly recordApi = inject(RecordApi);
  private readonly resolver = inject(ActionResolver);
  private readonly actionStack = inject(ActionStack);
  private readonly crisolUrl = inject(CrisolUrl);
  private readonly router = inject(Router);

  readonly trail = input.required<ResolvedStackEntry[]>();
  readonly model = input.required<string>();
  readonly recordId = input.required<number>();

  protected readonly available = computed(
    () =>
      this.model() !== AttachmentsButton.model &&
      this.resolver.resolve([{ path: AttachmentsButton.actionPath, activeId: null, resId: null }]) !== null,
  );
  private readonly domain = computed<Domain>(() => [
    ['res_model', '=', this.model()],
    ['res_id', '=', this.recordId()],
    ['res_field', '=', false],
  ]);
  protected readonly countQuery = injectQuery(() => ({
    ...this.recordApi.countQuery(AttachmentsButton.model, this.domain()),
    enabled: this.available(),
  }));

  protected open(): void {
    const stack = this.actionStack.withAction(this.trail(), AttachmentsButton.actionPath, this.recordId());
    void this.router.navigateByUrl(this.crisolUrl.serialize(stack));
  }
}
