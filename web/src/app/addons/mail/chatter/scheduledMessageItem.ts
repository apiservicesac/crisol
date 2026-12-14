import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { ErrorReporter } from '../../../core/feedback/errorReporter';
import { DateTimeFormatter } from '../../../core/format/dateTimeFormatter';
import { Icon } from '../../../design/icon/icon';
import { MailApi } from '../api/mailApi';
import type { ScheduledThreadMessage } from '../api/scheduledThreadMessage';

@Component({
  selector: 'crisol-scheduled-message-item',
  imports: [Icon, TranslocoPipe],
  template: `
    <span class="grid size-8 place-items-center rounded-full bg-accent-soft text-accent" aria-hidden="true">
      <crisol-icon name="clock" [size]="15" />
    </span>
    <div class="min-w-0">
      <p class="m-0 text-sm">
        <b class="font-medium">{{ 'mail.scheduledFor' | transloco: { date: when() } }}</b>
        @if (message().author_id; as author) {
          <span class="text-muted"> · {{ author[1] }}</span>
        }
      </p>
      @if (message().subject; as subject) {
        <p class="m-0 font-medium">{{ subject }}</p>
      }
      @if (message().body; as body) {
        <div class="text-sm text-muted [&_p]:my-0.5" [innerHTML]="body"></div>
      }
      @if (message().email_cc; as cc) {
        <p class="m-0 text-xs text-subtle">{{ 'mail.cc' | transloco }}: {{ cc }}</p>
      }
      @if (canWrite()) {
        <div class="mt-0.5 flex flex-wrap gap-2.5 text-sm">
          <button type="button" class="text-accent hover:underline hover:underline-offset-2" (click)="sendNow()">
            {{ 'mail.sendNow' | transloco }}
          </button>
          <button type="button" class="text-accent hover:underline hover:underline-offset-2" (click)="cancel()">
            {{ 'common.cancel' | transloco }}
          </button>
        </div>
      }
    </div>
  `,
  host: { class: 'grid grid-cols-[32px_minmax(0,1fr)] gap-x-2.5 px-1.5 py-2' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ScheduledMessageItem {
  private readonly mailApi = inject(MailApi);
  private readonly dates = inject(DateTimeFormatter);
  private readonly errorReporter = inject(ErrorReporter);

  readonly message = input.required<ScheduledThreadMessage>();
  readonly canWrite = input(false);

  protected readonly when = computed(() => this.dates.dateTime(new Date(this.message().scheduled_date)));

  protected async sendNow(): Promise<void> {
    await this.errorReporter.attempt(() => this.mailApi.postScheduledMessage(this.message().id));
  }

  protected async cancel(): Promise<void> {
    await this.errorReporter.attempt(() => this.mailApi.cancelScheduledMessage(this.message().id));
  }
}
