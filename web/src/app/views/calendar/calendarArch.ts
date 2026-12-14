import type { ArchElement } from '../../core/api/types/archElement';
import type { FieldDescriptions } from '../../core/api/types/fieldDescription';
import { ArchElementReader } from '../../core/arch/archElementReader';

export type CalendarScale = 'month' | 'week';

export interface CalendarLayout {
  dateStart: string;
  dateStop: string | null;
  color: string | null;
  scale: CalendarScale;
  titleField: string | null;
  allDay: boolean;
}

export class CalendarArch {
  static read(arch: ArchElement | null, fields: FieldDescriptions): CalendarLayout | null {
    if (!arch) {
      return null;
    }
    const reader = new ArchElementReader(arch);
    const dateStart = reader.attribute('date_start');
    if (!dateStart || !fields[dateStart]) {
      return null;
    }
    const dateStop = reader.attribute('date_stop');
    const color = reader.attribute('color');
    const titleField = ArchElementReader.fields(arch)
      .map((field) => field.attrs['name'])
      .find((name) => name !== undefined && fields[name] !== undefined);
    return {
      dateStart,
      dateStop: dateStop && fields[dateStop] ? dateStop : null,
      color: color && fields[color] ? color : null,
      scale: reader.attribute('mode') === 'week' ? 'week' : 'month',
      titleField: titleField ?? (fields['name'] ? 'name' : null),
      allDay: fields[dateStart].type === 'date',
    };
  }
}
