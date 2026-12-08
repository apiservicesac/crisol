import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { DateTimeFormatter } from '../../../core/format/dateTimeFormatter';
import { Icon } from '../../../design/icon/icon';
import { Select } from '../../../design/select/select';
import { Tooltip } from '../../../design/tooltip/tooltip';
import { ArchElementReader } from '../../../core/arch/archElementReader';
import { FieldWidget } from '../../../views/form/widgets/fieldWidget';

/**
 * Odoo's `timezone_mismatch`: the timezone select, with a warning when it differs from the browser's (the offset is
 * the field `options="{'tz_offset_field': ...}"` names, `tz_offset` by default) or when there is none; the chosen
 * timezone then shows its current time.
 */
@Component({
  selector: 'crisol-timezone-mismatch-widget',
  imports: [Icon, Select, Tooltip, TranslocoPipe],
  template: `
    <div class="flex items-center gap-2">
      <crisol-select
        class="min-w-0 flex-1"
        [selectId]="inputId()"
        [inline]="true"
        [options]="options()"
        [placeholder]="''"
        [value]="selected()"
        [disabled]="readonly()"
        [invalid]="invalid()"
        [dirty]="changed()"
        (valueChange)="choose($event)"
      />
      @if (mismatch()) {
        <span
          class="text-warning"
          role="img"
          [attr.aria-label]="warning() | transloco"
          [crisolTooltip]="warning() | transloco"
        >
          <crisol-icon name="warning" [size]="16" />
        </span>
      }
    </div>
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class TimezoneMismatchWidget extends FieldWidget {
  private readonly dates = inject(DateTimeFormatter);

  protected readonly selected = computed(() => {
    const value = this.value();
    return typeof value === 'string' ? value : '';
  });
  /** The user's offset, `+0530`. */
  private readonly userOffset = computed(() => {
    const offset =
      this.form.state.values()[new ArchElementReader(this.node()).optionText('tz_offset_field') ?? 'tz_offset'];
    return typeof offset === 'string' ? offset : '';
  });
  protected readonly mismatch = computed(() =>
    this.selected() === ''
      ? true
      : this.userOffset() !== '' && this.userOffset() !== TimezoneMismatchWidget.browserOffset(),
  );
  protected readonly warning = computed(() =>
    this.selected() === '' ? 'form.timezoneMissing' : 'form.timezoneMismatch',
  );
  protected readonly options = computed(() =>
    (this.field().selection ?? []).map(([value, label]) => ({
      value,
      label: this.mismatch() && value === this.selected() ? `${label} (${this.userTime()})` : label,
    })),
  );

  protected choose(value: string): void {
    this.setValue(value === '' ? false : value);
  }

  /** The time now in the chosen timezone, written as the browser's local time. */
  private userTime(): string {
    const match = /([+-])(\d{2})(\d{2})/.exec(this.userOffset());
    if (!match) {
      return '';
    }
    const sign = match[1] === '-' ? -1 : 1;
    const userMinutes = sign * (Number(match[2]) * 60 + Number(match[3]));
    const shifted = new Date(Date.now() + (userMinutes + new Date().getTimezoneOffset()) * 60_000);
    return this.dates.dateTime(shifted);
  }

  /** The browser's offset as `+HHMM`. */
  private static browserOffset(): string {
    const minutes = -new Date().getTimezoneOffset();
    const sign = minutes < 0 ? '-' : '+';
    const absolute = Math.abs(minutes);
    return `${sign}${String(Math.floor(absolute / 60)).padStart(2, '0')}${String(absolute % 60).padStart(2, '0')}`;
  }
}
