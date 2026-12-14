import { ChangeDetectionStrategy, Component, computed, effect, input, signal } from '@angular/core';
import { StableColor } from '../../core/format/stableColor';
import { Icon } from '../icon/icon';

export type AvatarSize = 'xs' | 'sm' | 'md' | 'lg' | 'xl' | '2xl' | 'card' | 'kanban' | 'portrait';

@Component({
  selector: 'crisol-avatar',
  imports: [Icon],
  template: `
    @if (src() && !failed()) {
      <img class="size-full object-cover" alt="" loading="lazy" [src]="src()" (error)="failed.set(true)" />
    } @else if (company()) {
      <crisol-icon name="company" [size]="iconSize()" [strokeWidth]="1.4" />
    } @else {
      {{ text() }}
    }
  `,
  host: {
    '[class]': 'classes()',
    '[style.background-color]': 'showsImage() || company() ? null : color()',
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

  private static readonly iconSizes: Record<AvatarSize, number> = {
    xs: 12,
    sm: 13,
    md: 14,
    lg: 16,
    xl: 18,
    '2xl': 20,
    card: 24,
    kanban: 34,
    portrait: 42,
  };

  readonly name = input.required<string>();
  readonly size = input<AvatarSize>('lg');
  readonly src = input<string | null>(null);
  /** A company without a picture shows a building, like its form, instead of its initial. */
  readonly company = input(false);

  protected readonly failed = signal(false);
  protected readonly showsImage = computed(() => Boolean(this.src()) && !this.failed());
  protected readonly color = computed(() => StableColor.stableColor(this.name()));
  protected readonly text = computed(() => StableColor.initial(this.name()));
  protected readonly iconSize = computed(() => Avatar.iconSizes[this.size()]);
  protected readonly classes = computed(
    () =>
      `grid shrink-0 place-items-center overflow-hidden leading-none select-none ${Avatar.sizeClasses[this.size()]}` +
      (this.showsImage() ? ' bg-sunken' : this.company() ? ' bg-sunken text-subtle' : ' text-on-accent'),
  );

  constructor() {
    effect(() => {
      this.src();
      this.failed.set(false);
    });
  }
}
