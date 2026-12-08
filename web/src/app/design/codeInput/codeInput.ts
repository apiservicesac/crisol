import { ChangeDetectionStrategy, Component, ElementRef, input, output, signal, viewChildren } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

/**
 * A six-digit code in six boxes, a dash after the third: typing moves to the next box, Backspace and the arrows move
 * back and forth, a pasted code fills them all; `completed` gives the code once every box has its digit.
 */
@Component({
  selector: 'crisol-code-input',
  imports: [TranslocoPipe],
  template: `
    <fieldset class="m-0 flex items-center gap-1.5 border-0 p-0">
      <legend class="sr-only">{{ label() }}</legend>
      @for (digit of digits(); track $index; let index = $index) {
        <input
          #box
          class="h-11.5 w-10 shrink-0 rounded-md border border-line-strong bg-surface text-center text-xl font-medium
            text-ink tabular-nums outline-none transition-[border-color,box-shadow] duration-120 focus:border-accent
            focus:shadow-focus aria-invalid:border-[color-mix(in_srgb,var(--color-danger)_60%,var(--color-line-strong))]"
          inputmode="numeric"
          maxlength="1"
          [attr.autocomplete]="index === 0 ? 'one-time-code' : 'off'"
          [attr.aria-label]="'login.secondFactor.digit' | transloco: { number: index + 1 }"
          [attr.aria-invalid]="invalid() || null"
          [value]="digit"
          (input)="type(index, $event)"
          (keydown)="move(index, $event)"
          (paste)="paste(index, $event)"
        />
        @if (index === 2) {
          <span class="h-[1.5px] max-w-3 flex-1 bg-line-strong" aria-hidden="true"></span>
        }
      }
    </fieldset>
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CodeInput {
  static readonly digitCount = 6;

  readonly label = input.required<string>();
  readonly invalid = input(false);
  readonly changed = output<string>();
  readonly completed = output<string>();

  protected readonly digits = signal<string[]>(Array.from({ length: CodeInput.digitCount }, () => ''));
  private readonly boxes = viewChildren<ElementRef<HTMLInputElement>>('box');

  /** Empties the boxes and focuses the first (after a wrong code). */
  clear(): void {
    this.digits.set(Array.from({ length: CodeInput.digitCount }, () => ''));
    this.focus(0);
  }

  protected type(index: number, event: Event): void {
    if (!(event.target instanceof HTMLInputElement)) {
      return;
    }
    const typed = event.target.value.replace(/\D/g, '');
    if (typed.length > 1) {
      this.fill(index, typed);
      return;
    }
    event.target.value = typed;
    this.set(index, typed);
    if (typed && index < CodeInput.digitCount - 1) {
      this.focus(index + 1);
    }
  }

  protected move(index: number, event: KeyboardEvent): void {
    if (event.key === 'Backspace' && !this.digits()[index] && index > 0) {
      event.preventDefault();
      this.set(index - 1, '');
      this.focus(index - 1);
    } else if (event.key === 'ArrowLeft' && index > 0) {
      this.focus(index - 1);
    } else if (event.key === 'ArrowRight' && index < CodeInput.digitCount - 1) {
      this.focus(index + 1);
    }
  }

  protected paste(index: number, event: ClipboardEvent): void {
    const pasted = (event.clipboardData?.getData('text') ?? '').replace(/\D/g, '');
    if (pasted) {
      event.preventDefault();
      this.fill(index, pasted);
    }
  }

  private fill(from: number, digits: string): void {
    const next = [...this.digits()];
    for (let offset = 0; offset < Math.min(digits.length, CodeInput.digitCount - from); offset++) {
      next[from + offset] = digits.charAt(offset);
    }
    this.publish(next);
    this.focus(Math.min(CodeInput.digitCount - 1, from + digits.length));
  }

  private set(index: number, digit: string): void {
    const next = [...this.digits()];
    next[index] = digit;
    this.publish(next);
  }

  private publish(digits: string[]): void {
    this.digits.set(digits);
    const code = digits.join('');
    this.changed.emit(code);
    if (code.length === CodeInput.digitCount) {
      this.completed.emit(code);
    }
  }

  private focus(index: number): void {
    this.boxes()[index]?.nativeElement.focus();
  }
}
