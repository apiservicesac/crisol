import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { Skeleton } from '../../../../design/skeleton/skeleton';
import { SegmentedControl, type SegmentedOption } from '../../../../design/segmentedControl/segmentedControl';
import { injectQuery } from '@tanstack/angular-query';
import { RecordApi } from '../../../../core/api/recordApi';
import type { FieldValue } from '../../../../core/api/types/fieldValue';
import { FieldWidget } from '../fieldWidget';
import { ScreenLoads } from '../../../shared/screenLoads';

interface BadgeOption {
  value: string;
  label: string;
  stored: FieldValue;
}

@Component({
  selector: 'crisol-selection-badge-widget',
  imports: [SegmentedControl, Skeleton],
  template: `
    @if (loading()) {
      <crisol-skeleton class="h-7 w-48" />
    }
    @if (options().length <= segmentedLimit) {
      <crisol-segmented-control
        [options]="segments()"
        [value]="selected() ?? ''"
        [label]="field().string"
        [disabled]="readonly()"
        (changed)="choose($event)"
      />
    } @else {
      <div class="flex flex-wrap gap-1.5" role="radiogroup" [attr.aria-label]="field().string">
        @for (option of options(); track option.value) {
          <button
            type="button"
            role="radio"
            class="rounded-sm border px-3 py-1 text-sm"
            [class]="
              option.value === selected()
                ? 'border-accent bg-accent-soft font-semibold text-accent'
                : 'border-line bg-surface text-ink hover:bg-hover'
            "
            [attr.aria-checked]="option.value === selected()"
            [disabled]="readonly()"
            (click)="setValue(option.stored)"
          >
            {{ option.label }}
          </button>
        }
      </div>
    }
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SelectionBadgeWidget extends FieldWidget {
  protected readonly segmentedLimit = 4;
  private readonly recordApi = inject(RecordApi);

  protected readonly loading = computed(() => this.records.isPending() && this.records.isEnabled());
  private readonly records = injectQuery(() => ({
    ...this.recordApi.nameSearchQuery(this.field().relation ?? '', ''),
    enabled: this.field().type === 'many2one' && Boolean(this.field().relation),
  }));

  constructor() {
    super();
    ScreenLoads.holdWhile(computed(() => this.records.isLoading()));
  }

  protected readonly options = computed<BadgeOption[]>(() => {
    if (this.field().type === 'many2one') {
      return (this.records.data() ?? []).map(([id, label]) => ({ value: String(id), label, stored: [id, label] }));
    }
    return (this.field().selection ?? []).map(([value, label]) => ({ value, label, stored: value }));
  });

  protected readonly segments = computed<SegmentedOption[]>(() =>
    this.options().map((option) => ({ value: option.value, label: option.label })),
  );

  protected choose(value: string): void {
    const option = this.options().find((candidate) => candidate.value === value);
    if (option) {
      this.setValue(option.stored);
    }
  }

  protected readonly selected = computed(() => {
    const value = this.value();
    if (Array.isArray(value)) {
      return String(value[0]);
    }
    return typeof value === 'string' || typeof value === 'number' ? String(value) : '';
  });
}
