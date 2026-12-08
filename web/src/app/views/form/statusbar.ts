import { CdkConnectedOverlay, CdkOverlayOrigin, type ConnectedPosition } from '@angular/cdk/overlay';
import { ChangeDetectionStrategy, Component, computed, inject, input, signal } from '@angular/core';
import type { ArchElement } from '../../core/api/types/viewArch';
import { ArchElementReader } from '../../core/arch/archElementReader';
import { Viewport } from '../../core/layout/viewport';
import { Icon } from '../../design/icon/icon';
import { StatusbarShape } from './statusbarShape';
import { FormContext } from './host/formContext';

/**
 * `<field widget="statusbar">` in the header: the selection as arrow steps, clickable with `clickable="1"`. As in
 * Odoo, every step is outlined and the current one is tinted with the accent; the outline is the step's own shape
 * drawn one pixel larger than its fill. On a phone only the current step shows, opening the list of steps.
 */
@Component({
  selector: 'crisol-statusbar',
  imports: [CdkConnectedOverlay, CdkOverlayOrigin, Icon],
  templateUrl: './statusbar.html',
  host: { class: 'flex', role: 'group', '[attr.aria-label]': 'label()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Statusbar {
  protected readonly form = inject(FormContext);
  protected readonly viewport = inject(Viewport);
  readonly node = input.required<ArchElement>();

  /** Under the current step, aligned with its right edge (it sits at the end of the header). */
  protected readonly positions: ConnectedPosition[] = [
    { originX: 'end', originY: 'bottom', overlayX: 'end', overlayY: 'top' },
  ];
  protected readonly open = signal(false);

  private readonly fieldName = computed(() => this.node().attrs['name'] ?? '');
  private readonly field = computed(() => this.form.fields()[this.fieldName()]);
  protected readonly label = computed(() => this.field()?.string ?? '');
  protected readonly current = computed(() => this.form.state.values()[this.fieldName()]);
  protected readonly currentLabel = computed(
    () => this.steps().find((step) => step.value === this.current())?.label ?? this.label(),
  );
  protected readonly clickable = computed(() => new ArchElementReader(this.node()).isTrue('clickable'));
  protected readonly steps = computed(() => {
    const visible = (this.node().attrs['statusbar_visible'] ?? '').split(',').filter(Boolean);
    return (this.field()?.selection ?? [])
      .filter(([value]) => visible.length === 0 || visible.includes(value) || value === this.current())
      .map(([value, label]) => ({ value, label }));
  });

  /** A step: an arrow outlined in the strong line, the current one in the accent's soft tone. */
  protected stepClasses(active: boolean, first: boolean, last: boolean): string {
    return (
      'relative flex h-7.5 items-center bg-line-strong text-sm whitespace-nowrap disabled:cursor-default ' +
      StatusbarShape.of(first, last).outer +
      (active ? ' z-1 font-medium text-accent' : ' text-muted enabled:hover:text-ink')
    );
  }

  protected fillClasses(active: boolean, first: boolean, last: boolean): string {
    return 'absolute inset-px ' + StatusbarShape.of(first, last).inner + (active ? ' bg-accent-soft' : ' bg-surface');
  }

  protected choose(value: string): void {
    this.open.set(false);
    this.form.state.setValue(this.fieldName(), value);
  }
}
