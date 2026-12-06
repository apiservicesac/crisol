import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { RecordApi } from '../../../core/api/recordApi';
import type { Many2oneValue } from '../../../core/api/types/recordValues';
import { Icon } from '../../../design/icon/icon';
import { RecordAutocomplete } from './recordAutocomplete';
import { FieldWidget } from './fieldWidget';

/** Tags: the related records' names as chips, removable, plus an autocomplete to add one. */
@Component({
  selector: 'crisol-many2many-widget',
  imports: [Icon, RecordAutocomplete, TranslocoPipe],
  template: `
    <div
      class="flex min-h-8 flex-wrap items-center gap-1.5 border-b border-transparent py-1 hover:border-line-strong focus-within:border-accent"
      [class.bg-dirty]="changed()"
    >
      @for (tag of tags(); track tag[0]) {
        <span
          class="inline-flex h-5.5 items-center gap-1 rounded-full bg-accent-soft pr-1 pl-2 text-xs font-semibold text-accent"
        >
          {{ tag[1] }}
          @if (!readonly()) {
            <button
              type="button"
              class="rounded-full opacity-70 hover:opacity-100"
              [attr.aria-label]="'many2many.remove' | transloco: { name: tag[1] }"
              (click)="remove(tag[0])"
            >
              <crisol-icon name="close" [size]="12" />
            </button>
          }
        </span>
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
export class Many2manyWidget extends FieldWidget {
  private readonly recordApi = inject(RecordApi);
  protected readonly ids = computed(() => {
    const value = this.value();
    const items: unknown[] = Array.isArray(value) ? value : [];
    return items.filter((item): item is number => typeof item === 'number');
  });
  private readonly names = injectQuery(() => ({
    ...this.recordApi.readQuery(this.field().relation ?? '', this.ids(), []),
    enabled: this.ids().length > 0 && Boolean(this.field().relation),
  }));
  /** Names of tags just picked, shown until the read of the related records catches up. */
  private readonly pickedNames = signal<ReadonlyMap<number, string>>(new Map());

  protected readonly tags = computed<Many2oneValue[]>(() => {
    const records = new Map((this.names.data() ?? []).map((record) => [record.id, record]));
    return this.ids().map((id) => {
      const record = records.get(id);
      const name = record?.['name'];
      return [id, typeof name === 'string' ? name : (this.pickedNames().get(id) ?? `#${id}`)];
    });
  });

  protected add(record: Many2oneValue): void {
    this.pickedNames.update((names) => new Map(names).set(record[0], record[1]));
    this.setValue([...this.ids(), record[0]]);
  }

  protected remove(id: number): void {
    this.setValue(this.ids().filter((candidate) => candidate !== id));
  }
}
