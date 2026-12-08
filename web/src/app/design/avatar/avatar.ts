import { ChangeDetectionStrategy, Component, computed, effect, input, signal } from '@angular/core';
import { StableColor } from '../../core/format/stableColor';

export type AvatarSize = 'initial' | 'user' | 'entry' | 'portraitSmall' | 'portrait';

/**
 * A record's image (`src`, from the image endpoint) or, without one or when it fails to load, its initials on a
 * color that is stable per name: people, companies and record portraits.
 */
@Component({
  selector: 'crisol-avatar',
  template: `
    @if (src() && !failed()) {
      <img class="size-full object-cover" alt="" loading="lazy" [src]="src()" (error)="failed.set(true)" />
    } @else {
      {{ text() }}
    }
  `,
  host: {
    '[class]': 'classes()',
    '[style.background-color]': 'showsImage() ? null : color()',
    'aria-hidden': 'true',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Avatar {
  private static readonly sizeClasses: Record<AvatarSize, string> = {
    initial: 'size-6 rounded-sm text-2xs',
    user: 'size-7.5 rounded-lg text-xs',
    entry: 'size-8 rounded-lg text-xs',
    portraitSmall: 'size-13 rounded-2xl text-2xl',
    portrait: 'size-full text-3xl',
  };

  readonly name = input.required<string>();
  readonly size = input<AvatarSize>('user');
  /** URL of the image; the initials show while it is missing or broken. */
  readonly src = input<string | null>(null);

  protected readonly failed = signal(false);
  protected readonly showsImage = computed(() => Boolean(this.src()) && !this.failed());
  protected readonly color = computed(() => StableColor.stableColor(this.name()));
  protected readonly text = computed(() => {
    const size = this.size();
    return StableColor.initials(this.name(), size === 'user' || size === 'entry' ? 2 : 1);
  });
  protected readonly classes = computed(
    () =>
      `grid shrink-0 place-items-center overflow-hidden font-semibold text-on-accent ${Avatar.sizeClasses[this.size()]}` +
      (this.showsImage() ? ' bg-sunken' : ''),
  );

  constructor() {
    effect(() => {
      this.src();
      this.failed.set(false);
    });
  }
}
