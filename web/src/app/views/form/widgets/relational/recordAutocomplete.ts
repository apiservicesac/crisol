import { ChangeDetectionStrategy, Component, computed, inject, input, output, signal } from '@angular/core';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { RecordApi } from '../../../../core/api/recordApi';
import type { Many2oneValue } from '../../../../core/api/types/recordValues';
import { Combobox } from '../../../../design/combobox/combobox';
import type { ComboboxCommand, ComboboxCommandChoice, ComboboxOption } from '../../../../design/combobox/comboboxItems';
import { SearchText } from '../../../../core/format/searchText';
import type { InputAppearance } from '../../../../design/input/input';

/**
 * The combobox of a related model, shared by many2one and many2many: `name_search` on every keystroke, the first
 * eight records, then «Search more…» when there are more, «Create "…"» (unless `no_create`) and «Create and edit…»
 * (unless `no_create_edit`).
 */
@Component({
  selector: 'crisol-record-autocomplete',
  imports: [Combobox, TranslocoPipe],
  template: `
    <crisol-combobox
      [inputId]="inputId()"
      [text]="displayText()"
      [currentKey]="currentKey()"
      [options]="options()"
      [commands]="commands()"
      [loading]="search.isPending()"
      [errorText]="search.isError() ? ('autocomplete.error' | transloco) : null"
      [placeholder]="placeholder()"
      [ariaLabel]="ariaLabel()"
      [invalid]="invalid()"
      [appearance]="appearance()"
      [caret]="caret()"
      [withTool]="withTool()"
      (queryChange)="query.set($event)"
      (openedChange)="opened($event)"
      (picked)="pick($event)"
      (cleared)="cleared.emit()"
      (commandChosen)="run($event)"
    >
      <ng-content select="[crisolComboboxTool]" ngProjectAs="[crisolComboboxTool]" />
    </crisol-combobox>
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class RecordAutocomplete {
  private static readonly shownCount = 8;

  private readonly recordApi = inject(RecordApi);
  private readonly transloco = inject(TranslocoService);
  readonly relation = input.required<string>();
  readonly inputId = input.required<string>();
  readonly displayText = input('');
  readonly currentId = input<number | null>(null);
  readonly excludedIds = input<number[]>([]);
  readonly placeholder = input('');
  readonly ariaLabel = input<string | null>(null);
  readonly invalid = input(false);
  readonly appearance = input<InputAppearance>('inline');
  readonly caret = input(true);
  readonly withTool = input(false);
  /** Offers «Create "…"» for the typed text. */
  readonly creatable = input(false);
  /** Offers «Create and edit…» for the typed text. */
  readonly editable = input(false);
  /** Offers «Search more…» when there are more records than shown. */
  readonly searchable = input(false);
  readonly selected = output<Many2oneValue>();
  readonly cleared = output();
  /** The typed text, for the record to create, create and edit, or search among all. */
  readonly createRequested = output<string>();
  readonly createAndEditRequested = output<string>();
  readonly searchMoreRequested = output<string>();

  protected readonly query = signal('');
  private readonly listOpen = signal(false);
  protected readonly search = injectQuery(() => ({
    ...this.recordApi.nameSearchQuery(this.relation(), this.query(), RecordAutocomplete.shownCount + 1),
    meta: { errorDisplay: 'inline' },
    enabled: this.listOpen(),
  }));
  private readonly results = computed(() =>
    (this.search.data() ?? []).filter(([id]) => !this.excludedIds().includes(id)),
  );
  protected readonly currentKey = computed(() => {
    const id = this.currentId();
    return id === null ? null : String(id);
  });
  protected readonly options = computed<ComboboxOption[]>(() =>
    this.results()
      .slice(0, RecordAutocomplete.shownCount)
      .map(([id, name]) => ({ key: String(id), label: name })),
  );
  protected readonly commands = computed<ComboboxCommand[]>(() => {
    const commands: ComboboxCommand[] = [];
    const typed = this.query().trim();
    if (this.searchable() && this.results().length > RecordAutocomplete.shownCount) {
      commands.push({ key: 'searchMore', label: this.transloco.translate('autocomplete.searchMore') });
    }
    const exists = this.results().some(
      ([, name]) => SearchText.normalizeSearchText(name) === SearchText.normalizeSearchText(typed),
    );
    if (typed && this.creatable() && !exists) {
      commands.push({ key: 'create', label: this.transloco.translate('autocomplete.create', { text: typed }) });
      if (this.editable()) {
        commands.push({ key: 'createAndEdit', label: this.transloco.translate('autocomplete.createAndEdit') });
      }
    }
    return commands;
  });

  protected opened(open: boolean): void {
    this.listOpen.set(open);
    if (!open) {
      this.query.set('');
    }
  }

  protected pick(option: ComboboxOption): void {
    const id = Number(option.key);
    this.selected.emit([id, option.label]);
  }

  protected run({ key: command, text }: ComboboxCommandChoice): void {
    if (command === 'searchMore') {
      this.searchMoreRequested.emit(text);
    } else if (command === 'create') {
      this.createRequested.emit(text.trim());
    } else if (command === 'createAndEdit') {
      this.createAndEditRequested.emit(text.trim());
    }
  }
}
