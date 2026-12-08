import { ChangeDetectionStrategy, Component, input } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

/**
 * The sign-in pages' card on the dot grid: a 375 pixel panel, the company's logo centred and large (or its initial
 * and name without one) over a hairline, the form, and «Powered by Crisol» under another hairline. On a phone the
 * panel takes the screen.
 */
@Component({
  selector: 'crisol-auth-card',
  imports: [TranslocoPipe],
  template: `
    <div
      class="grid min-h-full grid-rows-[minmax(24px,4fr)_auto_minmax(24px,6fr)] justify-items-center px-4 max-[520px]:grid-rows-[0_auto_1fr] max-[520px]:p-0"
    >
      <span></span>
      <main
        class="w-[min(375px,100%)] rounded-lg border border-line bg-surface px-6 pt-6 shadow-[0_1px_2px_rgb(21_25_29/0.05),0_10px_30px_-14px_rgb(21_25_29/0.2)] max-[520px]:min-h-screen max-[520px]:w-full max-[520px]:rounded-none max-[520px]:border-0 max-[520px]:shadow-none dark:shadow-[0_8px_28px_-12px_rgb(0_0_0/0.5)]"
      >
        <div class="flex min-h-24 items-center justify-center pt-1 pb-4.5">
          @if (logo(); as source) {
            <img
              class="block h-auto max-h-37.5 w-auto max-w-52.5 object-contain dark:box-content dark:max-h-32.5 dark:max-w-47.5 dark:rounded-md dark:bg-image-backdrop dark:px-3.5 dark:py-2.5"
              [src]="source"
              [alt]="'login.logoOf' | transloco: { name: name() }"
            />
          } @else {
            <div class="flex max-w-52.5 flex-col items-center gap-2.5" [attr.aria-label]="name()">
              <span
                class="grid size-14 place-items-center rounded-[14px] bg-accent text-2xl font-semibold text-on-accent"
                aria-hidden="true"
                >{{ initial() }}</span
              >
              <b class="text-center text-xl font-semibold tracking-[-0.01em]">{{ name() }}</b>
            </div>
          }
        </div>
        <hr class="-mx-6 border-0 border-t border-line" />
        <ng-content />
        <hr class="-mx-6 border-0 border-t border-line" />
        <footer class="flex justify-center pt-3 pb-3.5">
          <span class="inline-flex items-center gap-1.5 text-xs text-subtle">
            {{ 'login.poweredBy' | transloco }}
            <span class="inline-flex items-center gap-1.25 font-semibold text-muted">
              <i class="block size-2 scale-85 rotate-45 rounded-[2px] bg-accent" aria-hidden="true"></i>Crisol
            </span>
          </span>
        </footer>
      </main>
      <span></span>
    </div>
  `,
  host: { class: 'block h-dvh overflow-auto home-backdrop text-ink' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AuthCard {
  readonly name = input('');
  readonly logo = input<string | null>(null);

  protected initial(): string {
    return this.name().trim().charAt(0).toUpperCase();
  }
}
