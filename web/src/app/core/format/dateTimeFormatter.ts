import { Injectable, inject } from '@angular/core';
import { TranslocoService } from '@jsverse/transloco';
import { LocaleStore } from '../i18n/localeStore';
import { StrftimeFormatter } from './strftimeFormatter';

@Injectable({ providedIn: 'root' })
export class DateTimeFormatter {
  private readonly localeStore = inject(LocaleStore);
  private readonly transloco = inject(TranslocoService);

  date(value: string): string {
    const [year, month, day] = value.split('-').map(Number);
    return this.strftime(new Date(year ?? 1970, (month ?? 1) - 1, day ?? 1), this.localeStore.dateFormat());
  }

  dateTime(moment: Date): string {
    return this.strftime(moment, this.dateTimePattern());
  }

  timeOfDay(moment: Date): string {
    return this.strftime(moment, this.timePattern());
  }

  datePattern(): string {
    return this.localeStore.dateFormat();
  }

  dateTimePattern(): string {
    return `${this.datePattern()} ${this.timePattern()}`;
  }

  private timePattern(): string {
    return this.localeStore.timeFormat().replace(/:%S/, '');
  }

  relativeDay(moment: Date, now: Date = new Date()): string {
    const yesterday = new Date(now.getFullYear(), now.getMonth(), now.getDate() - 1);
    if (moment.toDateString() === now.toDateString()) {
      return this.transloco.translate('chatter.today');
    }
    if (moment.toDateString() === yesterday.toDateString()) {
      return this.transloco.translate('chatter.yesterday');
    }
    return this.strftime(moment, this.localeStore.dateFormat());
  }

  private strftime(moment: Date, pattern: string): string {
    return new StrftimeFormatter(this.localeStore.localeTag()).format(moment, pattern);
  }
}
