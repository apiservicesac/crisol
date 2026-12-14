import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { RecordApi } from '../../../../core/api/recordApi';
import { ServerJson } from '../../../../core/api/serverJson';
import type { FieldValue } from '../../../../core/api/types/fieldValue';
import { Button } from '../../../../design/button/button';
import { IconButton } from '../../../../design/iconButton/iconButton';
import { Input } from '../../../../design/input/input';
import { FieldWidget } from '../fieldWidget';

interface IdentifierType {
  key: string;
  label: string;
  placeholder: string;
}

@Component({
  selector: 'crisol-additional-identifiers-widget',
  imports: [Button, IconButton, Input, TranslocoPipe],
  template: `
    <div class="grid w-full gap-1.5">
      @for (entry of entries(); track entry.key) {
        <div class="grid grid-cols-[minmax(0,15rem)_minmax(0,1fr)_28px] items-center gap-2.5">
          <select
            #kind
            class="h-[var(--field-h,30px)] w-full border-0 border-b border-transparent bg-transparent text-ink outline-none hover:border-line-strong focus:border-accent"
            [attr.aria-label]="'identifiers.type' | transloco"
            [disabled]="readonly()"
            (change)="rename(entry.key, kind.value)"
          >
            @for (type of types(); track type.key) {
              <option
                [value]="type.key"
                [selected]="type.key === entry.key"
                [disabled]="type.key !== entry.key && used().has(type.key)"
              >
                {{ type.label }}
              </option>
            }
          </select>
          <input
            #value
            crisolInput
            [attr.aria-label]="labelOf(entry.key)"
            [placeholder]="placeholderOf(entry.key)"
            [value]="entry.value"
            [readonly]="readonly()"
            (input)="change(entry.key, value.value)"
          />
          @if (!readonly()) {
            <button
              crisol-icon-button
              type="button"
              icon="trash"
              variant="muted"
              size="sm"
              [iconSize]="14"
              [label]="'identifiers.remove' | transloco"
              (click)="remove(entry.key)"
            ></button>
          }
        </div>
      }
      @if (!readonly() && free().length > 0) {
        <button crisol-button type="button" variant="link" icon="plus" class="justify-self-start" (click)="add()">
          {{ 'identifiers.add' | transloco }}
        </button>
      }
    </div>
  `,
  host: { class: 'block w-full' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AdditionalIdentifiersWidget extends FieldWidget {
  static readonly partnerModel = 'res.partner';

  private readonly recordApi = inject(RecordApi);
  private readonly typesQuery = injectQuery(() => ({
    queryKey: ['partner', 'additionalIdentifierTypes'],
    queryFn: async () =>
      ServerJson.trustServerJson<IdentifierType[]>(
        await this.recordApi.call(AdditionalIdentifiersWidget.partnerModel, 'additional_identifier_types', []),
      ),
    staleTime: Infinity,
  }));

  protected readonly types = computed(() => this.typesQuery.data() ?? []);
  protected readonly entries = computed(() => {
    const value = this.value();
    return ServerJson.isRecordObject(value)
      ? Object.entries(value).map(([key, text]) => ({ key, value: typeof text === 'string' ? text : '' }))
      : [];
  });
  protected readonly used = computed(() => new Set(this.entries().map((entry) => entry.key)));
  protected readonly free = computed(() => this.types().filter((type) => !this.used().has(type.key)));

  protected labelOf(key: string): string {
    return this.types().find((type) => type.key === key)?.label ?? key;
  }

  protected placeholderOf(key: string): string {
    return this.types().find((type) => type.key === key)?.placeholder ?? '';
  }

  protected add(): void {
    const next = this.free()[0];
    if (next) {
      this.store([...this.entries(), { key: next.key, value: '' }]);
    }
  }

  protected change(key: string, text: string): void {
    this.store(this.entries().map((entry) => (entry.key === key ? { key, value: text } : entry)));
  }

  protected rename(key: string, next: string): void {
    this.store(this.entries().map((entry) => (entry.key === key ? { key: next, value: entry.value } : entry)));
  }

  protected remove(key: string): void {
    this.store(this.entries().filter((entry) => entry.key !== key));
  }

  private store(entries: { key: string; value: string }[]): void {
    this.setValue(
      entries.length > 0
        ? ServerJson.trustServerJson<FieldValue>(Object.fromEntries(entries.map((entry) => [entry.key, entry.value])))
        : false,
    );
  }
}
