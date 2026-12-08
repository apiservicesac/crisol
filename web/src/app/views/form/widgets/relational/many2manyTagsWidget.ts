import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { ServerJson } from '../../../../core/api/serverJson';
import { RecordApi } from '../../../../core/api/recordApi';
import { DialogService } from '../../../../design/dialog/dialogService';
import type { SelectRecordRequest } from '../../../dialogs/selectRecordRequest';
import type { Many2oneValue } from '../../../../core/api/types/recordValues';
import { Tag } from '../../../../design/tag/tag';
import { ArchElementReader } from '../../../../core/arch/archElementReader';
import type { RelatedTag } from '../../../../core/data/relatedTag';
import { RecordAutocomplete } from './recordAutocomplete';
import { FieldWidget } from '../fieldWidget';
import { ScreenLoads } from '../../../shared/screenLoads';

/**
 * Tags: the related records' names as chips in their colors (`options="{'color_field': 'color'}"`), removable, and
 * after them the combobox that adds one.
 */
@Component({
  selector: 'crisol-many2many-tags-widget',
  imports: [RecordAutocomplete, Tag, TranslocoPipe],
  template: `
    <div
      class="flex min-h-field w-full flex-wrap items-center gap-1 border-b py-0.75 transition-colors duration-120"
      [class]="stateClasses()"
    >
      @for (tag of tags(); track tag.id) {
        <crisol-tag
          [color]="tag.color"
          [removeLabel]="readonly() ? null : ('many2many.remove' | transloco: { name: tag.name })"
          (removed)="remove(tag.id)"
          >{{ tag.name }}</crisol-tag
        >
      }
      @if (!readonly()) {
        <crisol-record-autocomplete
          class="min-w-12 flex-1"
          appearance="bare"
          [caret]="false"
          [relation]="field().relation ?? ''"
          [inputId]="inputId()"
          [excludedIds]="ids()"
          [placeholder]="tags().length ? '' : ('many2many.add' | transloco)"
          [searchable]="true"
          (selected)="add($event)"
          (searchMoreRequested)="searchMore($event)"
        />
      }
    </div>
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Many2manyTagsWidget extends FieldWidget {
  private readonly recordApi = inject(RecordApi);
  private readonly dialogs = inject(DialogService);
  protected readonly ids = computed(() => ServerJson.relationIds(this.value()));
  private readonly names = injectQuery(() => ({
    ...this.recordApi.readQuery(this.field().relation ?? '', this.ids(), []),
    enabled: this.ids().length > 0 && Boolean(this.field().relation),
  }));

  constructor() {
    super();
    ScreenLoads.holdWhile(computed(() => this.names.isLoading()));
  }
  /** Names of tags just picked, shown until the read of the related records catches up. */
  private readonly pickedNames = signal<ReadonlyMap<number, string>>(new Map());

  /** `options="{'color_field': 'color'}"`: the related field holding each tag's color. */
  private readonly colorField = computed(() => new ArchElementReader(this.node()).optionText('color_field'));

  protected readonly tags = computed<RelatedTag[]>(() => {
    const records = new Map((this.names.data() ?? []).map((record) => [record.id, record]));
    const colorField = this.colorField();
    return this.ids().map((id) => {
      const record = records.get(id);
      const name = record?.['name'];
      const color = colorField ? record?.[colorField] : 0;
      return {
        id,
        name: typeof name === 'string' ? name : (this.pickedNames().get(id) ?? `#${id}`),
        color: typeof color === 'number' ? color : 0,
      };
    });
  });

  /** Invalid (after a failed save): the danger line, as the other fields. */
  protected readonly stateClasses = computed(() => {
    if (this.invalid()) {
      return 'border-danger';
    }
    return 'border-transparent hover:border-line-strong focus-within:border-accent';
  });

  protected add(record: Many2oneValue): void {
    this.pickedNames.update((names) => new Map(names).set(record[0], record[1]));
    this.setValue([...this.ids(), record[0]]);
  }

  /** Search more…: the related records to check, added together. */
  protected async searchMore(text: string): Promise<void> {
    const { SelectRecordDialog } = await import('../../../dialogs/selectRecordDialog');
    const picked = await this.dialogs.open<Many2oneValue[], SelectRecordRequest>(SelectRecordDialog, {
      label: this.field().string,
      data: {
        model: this.field().relation ?? '',
        title: this.field().string,
        query: text,
        multiple: true,
        excludedIds: this.ids(),
      },
    });
    for (const record of picked ?? []) {
      this.add(record);
    }
  }

  protected remove(id: number): void {
    this.setValue(this.ids().filter((candidate) => candidate !== id));
  }
}
