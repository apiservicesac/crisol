import { CdkConnectedOverlay, CdkOverlayOrigin } from '@angular/cdk/overlay';
import { ChangeDetectionStrategy, Component, computed, inject, input, output, signal } from '@angular/core';
import { DateTimeFormatter } from '../../core/format/dateTimeFormatter';
import { LocaleStore } from '../../core/i18n/localeStore';
import { StrftimeFormatter } from '../../core/format/strftimeFormatter';
import { StrftimeParser } from '../../core/format/strftimeParser';
import { Input } from '../input/input';
import { DatePicker } from './datePicker';

/**
 * A date (or date and time) field as Odoo's: the value written in the language's pattern, typed over or picked from
 * the date picker that opens under it. Typed text is read when the field is left or Enter is pressed; text that does
 * not fit the pattern is dropped and the previous value shown again.
 */
@Component({
  selector: 'crisol-date-input',
  imports: [CdkConnectedOverlay, CdkOverlayOrigin, DatePicker, Input],
  template: `
    <input
      crisolInput
      appearance="inline"
      cdkOverlayOrigin
      #origin="cdkOverlayOrigin"
      autocomplete="off"
      data-date-input
      [id]="inputId()"
      [value]="typed() ?? text()"
      [placeholder]="pattern()"
      [readOnly]="readonly()"
      [invalid]="invalid()"
      [attr.aria-expanded]="open()"
      (focus)="openPicker()"
      (click)="openPicker()"
      (input)="type($event)"
      (blur)="commit()"
      (keydown.enter)="commit(); open.set(false)"
      (keydown.escape)="open.set(false)"
      (keydown.tab)="open.set(false)"
    />
    <ng-template
      cdkConnectedOverlay
      [cdkConnectedOverlayOrigin]="origin"
      [cdkConnectedOverlayOpen]="open()"
      (overlayOutsideClick)="closeFrom($event)"
      (detach)="open.set(false)"
    >
      <crisol-date-picker class="mt-1" [selected]="value()" [withTime]="withTime()" (picked)="pick($event)" />
    </ng-template>
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class DateInput {
  private readonly dates = inject(DateTimeFormatter);
  private readonly localeStore = inject(LocaleStore);

  readonly value = input<Date | null>(null);
  readonly withTime = input(false);
  readonly inputId = input<string | null>(null);
  readonly readonly = input(false);
  readonly invalid = input(false);
  readonly changed = output<Date | null>();

  protected readonly open = signal(false);
  protected readonly typed = signal<string | null>(null);
  /** The language's pattern, shown as placeholder (`%d/%m/%Y` reads `dd/mm/aaaa`-like to the user). */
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
    }
  }

  /** Reads what was typed: empty clears the value, a fitting text sets it, anything else is dropped. */
  protected commit(): void {
    const typed = this.typed();
    this.typed.set(null);
    if (typed === null) {
      return;
    }
    if (typed.trim() === '') {
      this.changed.emit(null);
      return;
    }
    const parsed = new StrftimeParser(this.localeStore.localeTag()).parse(typed, this.pattern());
    if (parsed) {
      this.changed.emit(parsed);
    }
  }

  protected pick(moment: Date): void {
    this.typed.set(null);
    this.changed.emit(moment);
    if (!this.withTime()) {
      this.open.set(false);
    }
  }

  /** A click outside the picker closes it, unless it is on the field itself. */
  protected closeFrom(event: MouseEvent): void {
    if (!(event.target instanceof HTMLElement && event.target.id === this.inputId() && this.inputId() !== null)) {
      this.open.set(false);
    }
  }
}
