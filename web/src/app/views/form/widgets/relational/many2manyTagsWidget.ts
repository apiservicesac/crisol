import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { ServerJson } from '../../../../core/api/serverJson';
import { RecordApi } from '../../../../core/api/recordApi';
import type { Many2oneValue } from '../../../../core/api/types/recordValues';
import { Icon } from '../../../../design/icon/icon';
import { Tag } from '../../../../design/tag/tag';
import { ArchElementReader } from '../../../../core/arch/archElementReader';
import type { RelatedTag } from '../../../../core/data/relatedTag';
import { RecordAutocomplete } from './recordAutocomplete';
import { FieldWidget } from '../fieldWidget';

/**
 * Tags: the related records' names as chips in their colors (`options="{'color_field': 'color'}"`), removable, plus
 * an autocomplete to add one.
 */
@Component({
  selector: 'crisol-many2many-tags-widget',
  imports: [Icon, RecordAutocomplete, Tag, TranslocoPipe],
  template: `
    <div class="flex min-h-8 flex-wrap items-center gap-1.5 border-b py-1" [class]="stateClasses()">
      @for (tag of tags(); track tag.id) {
        <crisol-tag class="pr-1" [color]="tag.color">
          {{ tag.name }}
          @if (!readonly()) {
            <button
              type="button"
              class="rounded-full opacity-70 hover:opacity-100"
              [attr.aria-label]="'many2many.remove' | transloco: { name: tag.name }"
              (click)="remove(tag.id)"
            >
              <crisol-icon name="close" [size]="12" />
            </button>
          }
        </crisol-tag>
      }
      @if (!readonly()) {
        <crisol-record-autocomplete
          class="min-w-32 flex-1"
          [relation]="field().relation ?? ''"
          [inputId]="inputId()"
          [excludedIds]="ids()"
          [placeholder]="'many2many.add' | transloco"
          (selected)="add($event)"
        />
      }
    </div>
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Many2manyTagsWidget extends FieldWidget {
  private readonly recordApi = inject(RecordApi);
  protected readonly ids = computed(() => ServerJson.relationIds(this.value()));
  private readonly names = injectQuery(() => ({
    ...this.recordApi.readQuery(this.field().relation ?? '', this.ids(), []),
    enabled: this.ids().length > 0 && Boolean(this.field().relation),
  }));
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

  /** Invalid (after a failed save): the danger line on a pink background, as the other fields. */
  protected readonly stateClasses = computed(() => {
    if (this.invalid()) {
      return 'border-danger bg-danger-soft';
    }
    return `border-transparent hover:border-line-strong focus-within:border-accent ${this.changed() ? 'bg-dirty' : ''}`;
  });

  protected add(record: Many2oneValue): void {
    this.pickedNames.update((names) => new Map(names).set(record[0], record[1]));
    this.setValue([...this.ids(), record[0]]);
  }

  protected remove(id: number): void {
    this.setValue(this.ids().filter((candidate) => candidate !== id));
  }
}
