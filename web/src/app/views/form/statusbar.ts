import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import type { ArchElement } from '../../core/api/types/viewArch';
import { ArchElementReader } from '../../core/arch/archElementReader';
import { FormContext } from './host/formContext';

/**
 * `<field widget="statusbar">` in the header: the selection as arrow steps, clickable with `clickable="1"`. As in
 * Odoo, every step is outlined and the current one is tinted with the accent; the outline is the step's own shape
 * drawn one pixel larger than its fill.
 */
@Component({
  selector: 'crisol-statusbar',
  template: `
    @for (step of steps(); track step.value; let first = $first) {
      <button
        type="button"
        [class]="stepClasses(step.value === current(), first)"
        [disabled]="!clickable() || form.busy()"
        [attr.aria-current]="step.value === current() ? 'step' : null"
        (click)="choose(step.value)"
      >
        <span [class]="fillClasses(step.value === current(), first)"></span>
        <span class="relative">{{ step.label }}</span>
      </button>
    }
  `,
  host: { class: 'flex', role: 'group', '[attr.aria-label]': 'label()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Statusbar {
  protected readonly form = inject(FormContext);
  readonly node = input.required<ArchElement>();

  private readonly fieldName = computed(() => this.node().attrs['name'] ?? '');
  private readonly field = computed(() => this.form.fields()[this.fieldName()]);
  protected readonly label = computed(() => this.field()?.string ?? '');
  protected readonly current = computed(() => this.form.state.values()[this.fieldName()]);
  protected readonly clickable = computed(() => new ArchElementReader(this.node()).isTrue('clickable'));
  protected readonly steps = computed(() => {
    const visible = (this.node().attrs['statusbar_visible'] ?? '').split(',').filter(Boolean);
    return (this.field()?.selection ?? [])
      .filter(([value]) => visible.length === 0 || visible.includes(value) || value === this.current())
      .map(([value, label]) => ({ value, label }));
  });

  protected stepClasses(active: boolean, first: boolean): string {
    return (
      'relative flex h-control items-center pr-4 whitespace-nowrap disabled:cursor-default ' +
      (first ? 'status-arrow-first rounded-l-sm pl-3.5 ' : '-ml-1.5 status-arrow pl-5.5 ') +
      (active ? 'z-10 bg-accent-line font-semibold text-accent' : 'bg-line text-muted hover:text-ink')
    );
  }

  protected fillClasses(active: boolean, first: boolean): string {
    return (
      'absolute inset-px ' +
      (first ? 'status-arrow-first rounded-l-xs ' : 'status-arrow ') +
      (active ? 'bg-accent-soft' : 'bg-surface')
    );
  }

  protected choose(value: string): void {
    this.form.state.setValue(this.fieldName(), value);
  }
}
