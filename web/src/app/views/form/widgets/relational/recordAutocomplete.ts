import { ChangeDetectionStrategy, Component, computed, inject, input, output, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { RecordApi } from '../../../../core/api/recordApi';
import type { Many2oneValue } from '../../../../core/api/types/recordValues';
import { Icon } from '../../../../design/icon/icon';
import { Input } from '../../../../design/input/input';
import { Skeleton } from '../../../../design/skeleton/skeleton';

/**
 * ARIA combobox over `name_search` of a related model, shared by many2one and many2many. Hand-written instead of
 * `ngCombobox` because its options come from the server on every keystroke.
 */
@Component({
  selector: 'crisol-record-autocomplete',
  imports: [Icon, Input, Skeleton, TranslocoPipe],
  templateUrl: './recordAutocomplete.html',
  host: { class: 'group relative block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class RecordAutocomplete {
  private readonly recordApi = inject(RecordApi);
  readonly relation = input.required<string>();
  readonly inputId = input.required<string>();
  readonly displayText = input('');
  readonly excludedIds = input<number[]>([]);
  readonly placeholder = input('');
  readonly invalid = input(false);
  readonly dirty = input(false);
  readonly clearable = input(false);
  readonly selected = output<Many2oneValue>();
  readonly cleared = output();

  protected readonly open = signal(false);
  protected readonly typedText = signal<string | null>(null);
  protected readonly activeIndex = signal(0);
  protected readonly search = injectQuery(() => ({
    ...this.recordApi.nameSearchQuery(this.relation(), this.typedText() ?? ''),
    meta: { errorDisplay: 'inline' },
    enabled: this.open(),
  }));
  protected readonly results = computed(() =>
    (this.search.data() ?? []).filter(([id]) => !this.excludedIds().includes(id)),
  );
  protected readonly activeOptionId = computed(() =>
    this.open() && this.results()[this.activeIndex()] ? `${this.inputId()}-option-${this.activeIndex()}` : null,
  );

  protected openList(event: FocusEvent): void {
    if (event.target instanceof HTMLInputElement) {
      event.target.select();
    }
    this.open.set(true);
  }

  protected type(event: Event): void {
    if (event.target instanceof HTMLInputElement) {
      this.typedText.set(event.target.value);
      this.activeIndex.set(0);
      this.open.set(true);
    }
  }

  protected navigate(event: KeyboardEvent): void {
    const count = this.results().length;
    if (event.key === 'ArrowDown') {
      event.preventDefault();
      this.open.set(true);
      this.activeIndex.update((index) => Math.min(index + 1, Math.max(count - 1, 0)));
    } else if (event.key === 'ArrowUp') {
      event.preventDefault();
      this.activeIndex.update((index) => Math.max(index - 1, 0));
    } else if (event.key === 'Enter' && this.open()) {
      event.preventDefault();
      const result = this.results()[this.activeIndex()];
      if (result) {
        this.choose(result);
      }
    } else if (event.key === 'Escape' && this.open()) {
      event.stopPropagation();
      this.close();
    }
  }

  protected choose(result: Many2oneValue): void {
    this.selected.emit(result);
    this.close();
  }

  protected close(): void {
    this.open.set(false);
    this.typedText.set(null);
    this.activeIndex.set(0);
  }
}
