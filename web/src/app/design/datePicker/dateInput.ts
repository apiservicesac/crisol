import { CdkConnectedOverlay, CdkOverlayOrigin, type ConnectedPosition } from '@angular/cdk/overlay';
import { ChangeDetectionStrategy, Component, computed, inject, input, output, signal, viewChild } from '@angular/core';
import { DateShortcutParser } from '../../core/format/dateShortcutParser';
import { DateTimeFormatter } from '../../core/format/dateTimeFormatter';
import { LocaleStore } from '../../core/i18n/localeStore';
import { StrftimeFormatter } from '../../core/format/strftimeFormatter';
import { StrftimeParser } from '../../core/format/strftimeParser';
import { Icon } from '../icon/icon';
import { Input } from '../input/input';
import { DatePicker, type RangeRole } from './datePicker';

/**
 * A date (or date and time) field: the value in the language's pattern, typed over or picked from the date picker
 * that opens under it, left edge on the field's, above it when there is no room below. Typed text is read when the
 * field is left or Enter is pressed, in the pattern or as a shortcut (today, +3d, 24/12); what fits neither marks the
 * field invalid until corrected. While the picker is open the arrows and Page keys move its day and Enter picks it;
 * Alt+Down opens it. A calendar shows at the end of the field under the pointer.
 */
@Component({
  selector: 'crisol-date-input',
  imports: [CdkConnectedOverlay, CdkOverlayOrigin, DatePicker, Icon, Input],
  template: `
    <div class="group/date relative" cdkOverlayOrigin #origin="cdkOverlayOrigin">
      <input
        crisolInput
        appearance="inline"
        autocomplete="off"
        class="pr-5.5"
        data-date-input
        [id]="inputId()"
        [value]="typed() ?? text()"
        [readOnly]="readonly()"
        [invalid]="invalid() || unreadable()"
        [attr.aria-expanded]="open()"
        [attr.aria-haspopup]="'dialog'"
        (focus)="openPicker()"
        (click)="openPicker()"
        (input)="type($event)"
        (blur)="commit()"
        (keydown)="navigate($event)"
      />
      @if (!readonly()) {
        <crisol-icon
          name="calendar"
          class="pointer-events-none absolute top-1/2 right-0.5 -translate-y-1/2 text-muted opacity-0 transition-opacity
            duration-120 group-focus-within/date:opacity-100 group-hover/date:opacity-100"
          [size]="14"
        />
      }
    </div>
    <ng-template
      cdkConnectedOverlay
      [cdkConnectedOverlayOrigin]="origin"
      [cdkConnectedOverlayOpen]="open()"
      [cdkConnectedOverlayPositions]="positions"
      (overlayOutsideClick)="closeFrom($event)"
      (detach)="open.set(false)"
    >
      <crisol-date-picker
        [selected]="value()"
        [withTime]="withTime()"
        [rangeStart]="rangeStart()"
        [rangeEnd]="rangeEnd()"
        [rangeRole]="rangeRole()"
        (picked)="pick($event)"
        (cleared)="clear()"
      />
    </ng-template>
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class DateInput {
  private readonly dates = inject(DateTimeFormatter);
  private readonly localeStore = inject(LocaleStore);
  private readonly shortcuts = new DateShortcutParser();
  private readonly picker = viewChild(DatePicker);

  readonly value = input<Date | null>(null);
  readonly withTime = input(false);
  readonly inputId = input<string | null>(null);
  readonly readonly = input(false);
  readonly invalid = input(false);
  readonly rangeStart = input<Date | null>(null);
  readonly rangeEnd = input<Date | null>(null);
  readonly rangeRole = input<RangeRole | null>(null);
  readonly changed = output<Date | null>();

  protected readonly positions: ConnectedPosition[] = [
    { originX: 'start', originY: 'bottom', overlayX: 'start', overlayY: 'top', offsetY: 4 },
    { originX: 'start', originY: 'top', overlayX: 'start', overlayY: 'bottom', offsetY: -4 },
  ];
  protected readonly open = signal(false);
  protected readonly typed = signal<string | null>(null);
  protected readonly unreadable = signal(false);
  /** The language's pattern (`%d/%m/%Y`), in which the value is written and typed text is read. */
  protected readonly pattern = computed(() =>
    this.withTime() ? this.dates.dateTimePattern() : this.dates.datePattern(),
  );
  protected readonly text = computed(() => {
    const value = this.value();
    return value ? new StrftimeFormatter(this.localeStore.localeTag()).format(value, this.pattern()) : '';
  });

  protected openPicker(): void {
    if (!this.readonly()) {
      this.open.set(true);
    }
  }

  protected type(event: Event): void {
    if (event.target instanceof HTMLInputElement) {
      this.typed.set(event.target.value);
      this.unreadable.set(false);
    }
  }

  protected navigate(event: KeyboardEvent): void {
    if (event.key === 'ArrowDown' && event.altKey) {
      event.preventDefault();
      this.openPicker();
      return;
    }
    if (event.key === 'Enter') {
      event.preventDefault();
      if (this.typed() === null && this.open()) {
        this.picker()?.pickFocused();
        return;
      }
      this.commit();
      this.open.set(false);
    } else if (event.key === 'Escape' && this.open()) {
      event.stopPropagation();
      this.open.set(false);
    } else if (event.key === 'Tab') {
      this.open.set(false);
    } else if (this.open() && this.typed() === null && this.picker()?.handleKey(event)) {
      event.preventDefault();
    }
  }

  /** Reads what was typed: empty clears the value, the pattern or a shortcut sets it, anything else is invalid. */
  protected commit(): void {
    const typed = this.typed();
    if (typed === null) {
      return;
    }
    if (typed.trim() === '') {
      this.typed.set(null);
      this.changed.emit(null);
      return;
    }
    const parsed =
      new StrftimeParser(this.localeStore.localeTag()).parse(typed, this.pattern()) ??
      this.withCurrentTime(this.shortcuts.parse(typed, this.value()));
    if (parsed) {
      this.typed.set(null);
      this.changed.emit(parsed);
    } else {
      this.unreadable.set(true);
    }
  }

  protected pick(moment: Date): void {
    this.typed.set(null);
    this.unreadable.set(false);
    this.changed.emit(moment);
    this.open.set(false);
  }

  protected clear(): void {
    this.typed.set(null);
    this.unreadable.set(false);
    this.changed.emit(null);
    this.open.set(false);
  }

  /** A click outside the picker closes it, unless it is on the field itself. */
  protected closeFrom(event: MouseEvent): void {
    if (!(event.target instanceof HTMLElement && event.target.id === this.inputId() && this.inputId() !== null)) {
      this.open.set(false);
    }
  }

  /** A shortcut names a day: a date and time keeps the time it had (nine in the morning without one). */
  private withCurrentTime(day: Date | null): Date | null {
    if (!day || !this.withTime()) {
      return day;
    }
    const current = this.value();
    return new Date(
      day.getFullYear(),
      day.getMonth(),
      day.getDate(),
      current?.getHours() ?? 9,
      current?.getMinutes() ?? 0,
    );
  }
}
