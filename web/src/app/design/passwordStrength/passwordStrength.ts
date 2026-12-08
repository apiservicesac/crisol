import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { Icon } from '../icon/icon';

/** A rule of a new password and whether it holds. */
interface PasswordRule {
  key: string;
  met: boolean;
}

/**
 * How strong a new password is: four bars (red, amber, then green) with their word, and the rules it meets ticked
 * in green: eight characters, upper and lower case, a number, a symbol.
 */
@Component({
  selector: 'crisol-password-strength',
  imports: [Icon, TranslocoPipe],
  template: `
    <div class="mt-2.5 grid grid-cols-[repeat(4,1fr)_auto] items-center gap-1" aria-live="polite">
      @for (bar of bars; track bar) {
        <span class="h-0.75 rounded-xs transition-colors duration-150" [class]="barClasses(bar)"></span>
      }
      <em class="min-w-16 text-right text-xs text-muted not-italic">{{
        score() === 0 ? '' : ('login.strength.' + score() | transloco)
      }}</em>
    </div>
    <ul class="m-0 mt-2.5 grid list-none gap-1 p-0 text-xs">
      @for (rule of rules(); track rule.key) {
        <li
          class="flex items-center gap-1.5 transition-colors duration-150"
          [class]="rule.met ? 'text-success' : 'text-subtle'"
        >
          <crisol-icon name="check" [size]="12" [class]="rule.met ? 'opacity-100' : 'opacity-35'" />
          {{ 'login.rules.' + rule.key | transloco }}
        </li>
      }
    </ul>
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class PasswordStrength {
  static readonly minimumLength = 8;

  readonly password = input('');
  protected readonly bars = [1, 2, 3, 4];
  protected readonly rules = computed<PasswordRule[]>(() => {
    const password = this.password();
    return [
      { key: 'length', met: password.length >= PasswordStrength.minimumLength },
      { key: 'case', met: /[A-Z]/.test(password) && /[a-z]/.test(password) },
      { key: 'number', met: /\d/.test(password) },
      { key: 'symbol', met: /[^\w\s]/.test(password) },
    ];
  });
  /** 0 without a password, else 1 to 4 by the rules met (at least 1). */
  protected readonly score = computed(() =>
    this.password() === '' ? 0 : Math.max(1, this.rules().filter((rule) => rule.met).length),
  );

  protected barClasses(bar: number): string {
    const score = this.score();
    if (bar > score) {
      return 'bg-line';
    }
    return score === 1 ? 'bg-danger' : score === 2 ? 'bg-star' : 'bg-success';
  }
}
