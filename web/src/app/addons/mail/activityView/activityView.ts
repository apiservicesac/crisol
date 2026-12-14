import { ChangeDetectionStrategy, Component, computed, inject, input, output } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { RecordApi } from '../../../core/api/recordApi';
import type { ServerRecord } from '../../../core/api/types/serverRecord';
import { LocaleStore } from '../../../core/i18n/localeStore';
import { Icon } from '../../../design/icon/icon';
import type { RecordOpening } from '../../../views/list/listView';
import { MailApi } from '../api/mailApi';
import { ActivityIcon } from '../chatter/activityIcon';
import type { ActivityCell } from './activityCell';
import { ActivityMatrix } from './activityMatrix';

interface ActivityColumn {
  id: number;
  name: string;
  icon: ReturnType<typeof ActivityIcon.activityIcon>;
}

@Component({
  selector: 'crisol-activity-view',
  imports: [Icon, TranslocoPipe],
  templateUrl: './activityView.html',
  host: { class: 'block min-h-full border-t border-line bg-surface pb-18' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ActivityView {
  static readonly typeModel = 'mail.activity.type';

  readonly model = input.required<string>();
  readonly records = input.required<readonly ServerRecord[]>();
  readonly titleField = input.required<string | null>();
  readonly subtitleField = input.required<string | null>();
  readonly stale = input(false);
  readonly opened = output<RecordOpening>();

  private readonly recordApi = inject(RecordApi);
  private readonly localeStore = inject(LocaleStore);

  private readonly ids = computed(() => this.records().map((record) => record.id));
  private readonly types = injectQuery(() => ({
    ...this.recordApi.searchReadQuery(ActivityView.typeModel, {
      domain: ['|', ['res_model', '=', false], ['res_model', '=', this.model()]],
      fields: ['name', 'icon'],
      limit: 40,
      offset: 0,
    }),
    enabled: this.model() !== '',
  }));
  private readonly activities = injectQuery(() => ({
    ...this.recordApi.searchReadQuery(MailApi.activityModel, {
      domain: [
        ['res_model', '=', this.model()],
        ['res_id', 'in', this.ids()],
      ],
      fields: ['res_id', 'activity_type_id', 'date_deadline', 'summary'],
      limit: 2000,
      offset: 0,
    }),
    enabled: this.ids().length > 0,
  }));

  protected readonly columns = computed<ActivityColumn[]>(() =>
    (this.types.data()?.records ?? []).map((type) => ({
      id: type.id,
      name: ActivityView.text(type['name']),
      icon: ActivityIcon.activityIcon(typeof type['icon'] === 'string' ? type['icon'] : false),
    })),
  );
  protected readonly matrix = computed(() => new ActivityMatrix(this.activities.data()?.records ?? [], new Date()));

  private static text(value: unknown): string {
    if (Array.isArray(value)) {
      const name = ActivityView.at(value, 1);
      return typeof name === 'string' ? name : '';
    }
    return typeof value === 'string' ? value : '';
  }

  private static at(values: readonly unknown[], index: number): unknown {
    return values[index];
  }

  protected title(record: ServerRecord): string {
    const field = this.titleField();
    return (field ? ActivityView.text(record[field]) : '') || `#${String(record.id)}`;
  }

  protected subtitle(record: ServerRecord): string {
    const field = this.subtitleField();
    return field ? ActivityView.text(record[field]) : '';
  }

  protected initial(record: ServerRecord): string {
    return this.title(record).charAt(0).toLocaleUpperCase();
  }

  protected share(column: ActivityColumn): number {
    const total = this.records().length;
    return total === 0 ? 0 : (this.matrix().recordsWith(column.id) / total) * 100;
  }

  protected tone(cell: ActivityCell): string {
    if (cell.days < 0) {
      return 'bg-danger-soft text-danger';
    }
    return cell.days === 0 ? 'bg-warning-soft text-warning' : 'bg-success-soft text-success';
  }

  protected shortDate(cell: ActivityCell): string {
    const [year = 1970, month = 1, day = 1] = cell.deadline.split('-').map(Number);
    return new Intl.DateTimeFormat(this.localeStore.localeTag(), { day: 'numeric', month: 'short' }).format(
      new Date(year, month - 1, day),
    );
  }

  protected open(record: ServerRecord): void {
    this.opened.emit({ recordId: record.id, recordIds: this.ids() });
  }
}
