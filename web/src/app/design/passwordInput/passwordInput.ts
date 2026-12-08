import { ChangeDetectionStrategy, Component, input, model, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { Icon } from '../icon/icon';

/**
 * A password field of the sign-in pages: the boxed field with the show and hide button attached at its end, and a
 * warning under it while Caps Lock is on.
 */
@Component({
  selector: 'crisol-password-input',
  imports: [Icon, TranslocoPipe],
  template: `
    <div class="group/password flex">
      <input
        class="h-9.5 w-full min-w-0 rounded-l-md border border-line-strong bg-surface px-2.5 text-base text-ink outline-none
          transition-[border-color,box-shadow] duration-120 ease-out placeholder:text-placeholder
          hover:border-[color-mix(in_srgb,var(--color-ink)_28%,var(--color-line-strong))] focus:border-accent
          focus:shadow-focus aria-invalid:border-[color-mix(in_srgb,var(--color-danger)_60%,var(--color-line-strong))]"
        required
        [id]="inputId()"
        [type]="shown() ? 'text' : 'password'"
        [attr.autocomplete]="autocomplete()"
        [placeholder]="placeholder()"
        [attr.aria-invalid]="invalid() || null"
        [value]="value()"
        (input)="type($event)"
        (keyup)="checkCaps($event)"
        (keydown)="checkCaps($event)"
      />
      <button
        type="button"
        class="grid h-9.5 w-10 shrink-0 place-items-center rounded-r-md border border-l-0 border-line-strong bg-sunken
          text-muted hover:bg-hover-strong hover:text-ink group-focus-within/password:border-accent"
        [attr.aria-label]="(shown() ? 'login.hidePassword' : 'login.showPassword') | transloco"
        [attr.title]="(shown() ? 'login.hidePassword' : 'login.showPassword') | transloco"
        [attr.aria-pressed]="shown()"
        (click)="shown.set(!shown())"
      >
        <crisol-icon [name]="shown() ? 'eyeOff' : 'eye'" />
      </button>
    </div>
    @if (capsLock()) {
      <p class="mt-1.5 flex items-center gap-1.5 text-xs text-warning" role="status">
        <crisol-icon name="warning" [size]="14" />{{ 'login.capsLock' | transloco }}
      </p>
    }
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class PasswordInput {
  readonly inputId = input.required<string>();
  readonly autocomplete = input('current-password');
  readonly placeholder = input('');
  readonly invalid = input(false);
  readonly value = model('');

  protected readonly shown = signal(false);
  protected readonly capsLock = signal(false);

  protected type(event: Event): void {
    if (event.target instanceof HTMLInputElement) {
      this.value.set(event.target.value);
    }
  }

  /** Browsers' autofill sends plain `keydown`/`keyup` events, without modifier state: those leave the hint as is. */
  protected checkCaps(event: Event): void {
    if (event instanceof KeyboardEvent && typeof event.getModifierState === 'function') {
      this.capsLock.set(event.getModifierState('CapsLock'));
    }
  }
}
