import { ChangeDetectionStrategy, Component, computed, effect, input, signal } from '@angular/core';
import { StableColor } from '../../core/format/stableColor';

export type AvatarSize = 'xs' | 'sm' | 'md' | 'lg' | 'xl' | '2xl' | 'card' | 'kanban' | 'portrait';

/**
 * A record's image (`src`, from the image endpoint) or, without one or when it fails to load, its initial on a color
 * that is stable per name: people, companies and record portraits. From 20 pixels (a many2one's value) and 22 (a
 * menu row) to 64 (a kanban card); `portrait` fills its box.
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
    xs: 'size-5 rounded-sm text-[10px] font-medium',
    sm: 'size-5.5 rounded-sm text-[10px] font-medium',
    md: 'size-6 rounded-sm text-[11px] font-medium',
    lg: 'size-7 rounded-md text-xs font-medium',
    xl: 'size-8 rounded-md text-xs font-medium',
    '2xl': 'size-9 rounded-md text-sm font-medium',
    card: 'size-11 rounded-md text-[15px] font-normal',
    kanban: 'size-16 rounded-md text-[22px] font-normal',
    portrait: 'size-full rounded-lg text-[38px] font-normal',
  };

  readonly name = input.required<string>();
  readonly size = input<AvatarSize>('lg');
  /** URL of the image; the initials show while it is missing or broken. */
  readonly src = input<string | null>(null);

  protected readonly failed = signal(false);
  protected readonly showsImage = computed(() => Boolean(this.src()) && !this.failed());
  protected readonly color = computed(() => StableColor.stableColor(this.name()));
  protected readonly text = computed(() => StableColor.initial(this.name()));
  protected readonly classes = computed(
    () =>
      `grid shrink-0 place-items-center overflow-hidden leading-none text-on-accent select-none ${Avatar.sizeClasses[this.size()]}` +
      (this.showsImage() ? ' bg-sunken' : ''),
  );

  constructor() {
    effect(() => {
      this.src();
      this.failed.set(false);
    });
  }
}
