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
  template: `
    <input
      crisolInput
      appearance="inline"
      role="combobox"
      autocomplete="off"
      aria-autocomplete="list"
      [class.pr-7]="clearable() && displayText() !== ''"
      [id]="inputId()"
      [attr.aria-expanded]="open()"
      [attr.aria-controls]="inputId() + '-options'"
      [attr.aria-activedescendant]="activeOptionId()"
      [value]="typedText() ?? displayText()"
      [placeholder]="placeholder() || ('autocomplete.placeholder' | transloco)"
      [invalid]="invalid()"
      [dirty]="dirty()"
      (focus)="openList($event)"
      (blur)="close()"
      (input)="type($event)"
      (keydown)="navigate($event)"
    />
    @if (clearable() && displayText() !== '') {
      <button
        type="button"
        class="absolute top-1/2 right-1.5 -translate-y-1/2 rounded-xs p-0.5 text-subtle opacity-0 group-focus-within:opacity-100 group-hover:opacity-100 hover:text-ink focus-visible:opacity-100"
        [attr.aria-label]="'autocomplete.clear' | transloco"
        (mousedown)="$event.preventDefault()"
        (click)="cleared.emit()"
      >
        <crisol-icon name="close" [size]="14" />
      </button>
    }
    @if (open()) {
      <ul
        role="listbox"
        class="absolute top-full right-0 left-0 z-30 mt-1 max-h-64 overflow-y-auto rounded-xl border border-line bg-surface p-1.5 shadow-overlay"
        [id]="inputId() + '-options'"
      >
        @if (search.isPending()) {
          <li class="flex flex-col gap-2 px-2.5 py-2" aria-busy="true">
            <crisol-skeleton class="h-3.5 w-3/4" />
            <crisol-skeleton class="h-3.5 w-1/2" />
          </li>
        } @else if (search.isError()) {
          <li class="px-2.5 py-2 text-danger">{{ 'autocomplete.error' | transloco }}</li>
        } @else {
          @for (result of results(); track result[0]; let index = $index) {
            <li
              role="option"
              class="cursor-pointer rounded-sm px-2.5 py-1.75"
              [id]="inputId() + '-option-' + index"
              [attr.aria-selected]="index === activeIndex()"
              [class.bg-sunken]="index === activeIndex()"
              (mousedown)="$event.preventDefault()"
              (mousemove)="activeIndex.set(index)"
              tabindex="-1"
              (click)="choose(result)"
              (keydown.enter)="choose(result)"
            >
              {{ result[1] }}
            </li>
          } @empty {
            <li class="px-2.5 py-2 text-muted">{{ 'autocomplete.noResults' | transloco }}</li>
          }
        }
      </ul>
    }
  `,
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
