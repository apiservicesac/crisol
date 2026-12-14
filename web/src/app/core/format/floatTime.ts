export class FloatTime {
  private static readonly minutesPerHour = 60;

  static format(hours: number): string {
    const sign = hours < 0 ? '-' : '';
    const total = Math.round(Math.abs(hours) * FloatTime.minutesPerHour);
    const whole = Math.floor(total / FloatTime.minutesPerHour);
    const minutes = total % FloatTime.minutesPerHour;
    return `${sign}${whole.toString().padStart(2, '0')}:${minutes.toString().padStart(2, '0')}`;
  }

  static parse(text: string): number | null {
    const trimmed = text.trim();
    if (trimmed === '') {
      return null;
    }
    const negative = trimmed.startsWith('-');
    const unsigned = negative ? trimmed.slice(1) : trimmed;
    const clock = /^(\d{1,3}):([0-5]?\d)$/.exec(unsigned);
    let hours: number;
    if (clock) {
      hours = Number(clock[1]) + Number(clock[2]) / FloatTime.minutesPerHour;
    } else {
      hours = Number(unsigned.replace(',', '.'));
      if (!Number.isFinite(hours)) {
        return null;
      }
    }
    return negative ? -hours : hours;
  }
}
