import { CdkConnectedOverlay, type ConnectedPosition } from '@angular/cdk/overlay';
import {
  ChangeDetectionStrategy,
  Component,
  ElementRef,
  computed,
  effect,
  inject,
  input,
  output,
  signal,
} from '@angular/core';
import { Icon } from '../icon/icon';
import { Input, type InputAppearance } from '../input/input';
import type { ComboboxCommand, ComboboxCommandChoice, ComboboxOption } from './comboboxItems';
import { ComboboxList } from './comboboxList';
import { SearchText } from '../../core/format/searchText';

/**
 * The one dropdown list attached to a field (selection, many2one, many2many tags, privileges): the field's text with
 * a caret, and under it a list whose left edge is the field's, as wide as its longest choice and never narrower
 * than the field, that opens upwards when there is no room below. The current choice is bold with a tick; typing
 * filters (`filterLocally`) or hands the text to the parent (`queryChange`, a server search); the arrows, Enter and
 * Escape drive it. `commands` follow the choices in the accent. A tool (a many2one's open arrow) is projected with
 * `crisolComboboxTool` and replaces the caret.
 */
@Component({
  selector: 'crisol-combobox',
  imports: [CdkConnectedOverlay, ComboboxList, Icon, Input],
  templateUrl: './combobox.html',
  host: { class: 'relative block w-full' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Combobox {
  private static readonly minimumListWidth = 160;
  private static readonly viewportMargin = 8;

  protected readonly host = inject<ElementRef<HTMLElement>>(ElementRef);
  readonly inputId = input.required<string>();
  /** The current choice's text, shown while nothing is typed. */
  readonly text = input('');
  readonly currentKey = input<string | null>(null);
  readonly options = input<readonly ComboboxOption[]>([]);
  readonly commands = input<readonly ComboboxCommand[]>([]);
  /** Filters `options` by the typed text here, instead of the parent searching for them. */
  readonly filterLocally = input(false);
  readonly loading = input(false);
  readonly errorText = input<string | null>(null);
  readonly placeholder = input('');
  readonly ariaLabel = input<string | null>(null);
  readonly invalid = input(false);
  readonly disabled = input(false);
  readonly appearance = input<InputAppearance>('inline');
  readonly caret = input(true);
  /** Leaves room for a projected tool at the end of the field. */
  readonly withTool = input(false);
  /** A muted text, for a value that means "none" (No access). */
  readonly mutedText = input(false);

  readonly queryChange = output<string>();
  readonly picked = output<ComboboxOption>();
  readonly commandChosen = output<ComboboxCommandChoice>();
  /** Emitted when the text was erased and the field left: the parent may clear the value. */
  readonly cleared = output();
  readonly openedChange = output<boolean>();

  protected readonly open = signal(false);
  protected readonly typedText = signal<string | null>(null);
  protected readonly activeIndex = signal(-1);
  protected readonly minWidth = signal(Combobox.minimumListWidth);
  protected readonly maxWidth = signal(0);
  protected readonly positions: ConnectedPosition[] = [
    { originX: 'start', originY: 'bottom', overlayX: 'start', overlayY: 'top', offsetY: 2 },
    { originX: 'start', originY: 'top', overlayX: 'start', overlayY: 'bottom', offsetY: -2 },
  ];

  protected readonly shownOptions = computed(() => {
    const query = this.typedText();
    const options = this.options();
    return this.filterLocally() && query
      ? options.filter((option) => SearchText.matchesSearch(option.label, query))
      : options;
  });
  /** Choices then commands, as the arrows walk them. */
  private readonly rows = computed(() => [...this.shownOptions(), ...this.commands()]);
  protected readonly activeRowId = computed(() =>
    this.open() && this.activeIndex() >= 0 ? this.rowId(this.activeIndex()) : null,
  );

  constructor() {
    effect(() => {
      this.rows();
      this.activeIndex.set(this.initialIndex());
    });
  }

  protected focus(event: Event): void {
    if (event.target instanceof HTMLInputElement) {
      event.target.select();
    }
    this.show();
  }

  protected type(event: Event): void {
    if (event.target instanceof HTMLInputElement) {
      this.typedText.set(event.target.value);
      this.queryChange.emit(event.target.value);
      this.show();
    }
  }

  protected navigate(event: KeyboardEvent): void {
    const count = this.rows().length;
    if (event.key === 'ArrowDown') {
      event.preventDefault();
      if (!this.open()) {
        this.show();
        return;
      }
      this.moveTo(Math.min(this.activeIndex() + 1, count - 1));
    } else if (event.key === 'ArrowUp') {
      event.preventDefault();
      this.moveTo(Math.max(this.activeIndex() - 1, 0));
    } else if (event.key === 'Enter' && this.open()) {
      event.preventDefault();
      this.chooseRow(this.activeIndex());
    } else if (event.key === 'Escape' && this.open()) {
      event.stopPropagation();
      this.close();
    }
  }

  protected leave(): void {
    if (this.typedText() === '' && this.text() !== '') {
      this.cleared.emit();
    }
    this.close();
  }

  protected chooseRow(index: number): void {
    const optionCount = this.shownOptions().length;
    if (index < 0) {
      return;
    }
    if (index < optionCount) {
      const option = this.shownOptions()[index];
      if (option) {
        this.close();
        this.picked.emit(option);
      }
      return;
    }
    const command = this.commands()[index - optionCount];
    if (command) {
      const text = this.typedText() ?? '';
      this.close();
      this.commandChosen.emit({ key: command.key, text });
    }
  }

  private rowId(index: number): string {
    return `${this.inputId()}-list-row-${String(index)}`;
  }

  close(): void {
    if (this.open()) {
      this.openedChange.emit(false);
    }
    this.open.set(false);
    this.typedText.set(null);
  }

  private show(): void {
    const field = this.host.nativeElement.getBoundingClientRect();
    this.minWidth.set(Math.max(field.width, Combobox.minimumListWidth));
    this.maxWidth.set(Math.max(this.minWidth(), window.innerWidth - field.left - Combobox.viewportMargin));
    if (!this.open()) {
      this.open.set(true);
      this.openedChange.emit(true);
      this.activeIndex.set(this.initialIndex());
    }
  }

  /** Typing highlights the first choice; otherwise the current one, or none. */
  private initialIndex(): number {
    if (this.typedText()) {
      return this.rows().length > 0 ? 0 : -1;
    }
    return this.shownOptions().findIndex((option) => option.key === this.currentKey());
  }

  private moveTo(index: number): void {
    this.activeIndex.set(index);
    document.getElementById(this.rowId(index))?.scrollIntoView({ block: 'nearest' });
  }
}
