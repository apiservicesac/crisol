import { CdkConnectedOverlay, type ConnectedPosition } from '@angular/cdk/overlay';
import { ChangeDetectionStrategy, Component, ElementRef, computed, inject, input, output, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { RecordApi } from '../../../../core/api/recordApi';
import type { Many2oneValue } from '../../../../core/api/types/recordValues';
import { Icon } from '../../../../design/icon/icon';
import { Input, type InputAppearance } from '../../../../design/input/input';
import { Skeleton } from '../../../../design/skeleton/skeleton';

/**
 * ARIA combobox over `name_search` of a related model, shared by many2one and many2many. Hand-written instead of
 * `ngCombobox` because its options come from the server on every keystroke.
 */
@Component({
  selector: 'crisol-record-autocomplete',
  imports: [CdkConnectedOverlay, Icon, Input, Skeleton, TranslocoPipe],
  templateUrl: './recordAutocomplete.html',
  host: { class: 'group relative block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class RecordAutocomplete {
  private readonly recordApi = inject(RecordApi);
  protected readonly host = inject<ElementRef<HTMLElement>>(ElementRef);
  readonly relation = input.required<string>();
  readonly inputId = input.required<string>();
  readonly displayText = input('');
  readonly excludedIds = input<number[]>([]);
  readonly placeholder = input('');
  readonly invalid = input(false);
  readonly appearance = input<InputAppearance>('inline');
  readonly clearable = input(false);
  /** Odoo's many2one: the caret on hover and focus, so it reads as a choice and not as free text. */
  readonly caret = input(false);
  /** Offers to create a record named as typed («Create "…"», «Create and edit...»), unless `no_create`. */
  readonly creatable = input(false);
  /** Offers «Search More...» after the results. */
  readonly searchable = input(false);
  readonly selected = output<Many2oneValue>();
  readonly cleared = output();
  /** The typed text, for the record to create, create and edit, or search among all. */
  readonly createRequested = output<string>();
  readonly createAndEditRequested = output<string>();
  readonly searchMoreRequested = output<string>();

  protected readonly open = signal(false);
  /** The list is as wide as the field. */
  protected readonly listWidth = signal(0);
  /** Below the field, or above it when there is no room below, as Odoo's autocomplete. */
  protected readonly positions: ConnectedPosition[] = [
    { originX: 'start', originY: 'bottom', overlayX: 'start', overlayY: 'top', offsetY: 4 },
    { originX: 'start', originY: 'top', overlayX: 'start', overlayY: 'bottom', offsetY: -4 },
  ];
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
    this.showList();
  }

  protected type(event: Event): void {
    if (event.target instanceof HTMLInputElement) {
      this.typedText.set(event.target.value);
      this.activeIndex.set(0);
      this.showList();
    }
  }

  protected navigate(event: KeyboardEvent): void {
    const count = this.results().length;
    if (event.key === 'ArrowDown') {
      event.preventDefault();
      this.showList();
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

  /** Hands what was typed to the widget (create, create and edit, search more) and closes the list. */
  protected request(requested: { emit(text: string): void }): void {
    const text = this.typedText() ?? '';
    this.close();
    requested.emit(text);
  }

  protected close(): void {
    this.open.set(false);
    this.typedText.set(null);
    this.activeIndex.set(0);
  }

  private showList(): void {
    this.listWidth.set(this.host.nativeElement.offsetWidth);
    this.open.set(true);
  }
}
