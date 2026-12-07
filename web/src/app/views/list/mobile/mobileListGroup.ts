import { ChangeDetectionStrategy, Component, computed, input, output, signal } from '@angular/core';
import type { Domain } from '../../../core/api/types/domain';
import type { RecordGroup } from '../../../core/api/types/readGroup';
import { Icon } from '../../../design/icon/icon';
import { injectGroupRecords } from '../groupedRecords';
import type { ListColumn } from '../listColumn';
import type { RecordOpening } from '../listView';
import { MobileRecordRow } from './mobileRecordRow';

@Component({
  selector: 'crisol-mobile-list-group',
  imports: [Icon, MobileRecordRow],
  template: `
    <button
      type="button"
      class="flex w-full items-center gap-1 border-b border-line bg-sunken px-3 py-2.5 font-semibold"
      [attr.aria-expanded]="expanded()"
      (click)="expanded.set(!expanded())"
    >
      <crisol-icon [name]="expanded() ? 'chevronDown' : 'chevronRight'" [size]="14" />
      {{ group().label }} ({{ group().count }})
    </button>
    @if (expanded()) {
      @for (record of groupRecords.records(); track record.id) {
        <crisol-mobile-record-row
          [record]="record"
          [columns]="columns()"
          (opened)="opened.emit({ recordId: record.id, recordIds: recordIds() })"
        />
      }
    }
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MobileListGroup {
  readonly model = input.required<string>();
  readonly baseDomain = input.required<Domain>();
  readonly group = input.required<RecordGroup>();
  readonly columns = input.required<ListColumn[]>();
  readonly order = input.required<string>();
  readonly opened = output<RecordOpening>();

  protected readonly expanded = signal(false);
  protected readonly groupRecords = injectGroupRecords({
    model: this.model,
    baseDomain: this.baseDomain,
    group: this.group,
    fieldNames: computed(() => this.columns().map((column) => column.name)),
    order: this.order,
    expanded: this.expanded,
  });
  protected readonly recordIds = computed(() => this.groupRecords.records().map((record) => record.id));
}
