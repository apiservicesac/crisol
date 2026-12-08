import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import type { ArchElement } from '../../core/api/types/viewArch';
import { ArchElementReader } from '../../core/arch/archElementReader';
import { FormContext } from './host/formContext';

/** `<field widget="statusbar">` in the header: the selection as arrow steps, clickable with `clickable="1"`. */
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
        {{ step.label }}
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
      'flex h-8 items-center pr-4 font-medium disabled:cursor-default ' +
      (first ? 'status-arrow-first rounded-l-sm pl-3.5 ' : '-ml-1.5 status-arrow pl-5.5 ') +
      (active ? 'bg-accent text-on-accent' : 'bg-sunken text-muted')
    );
  }

  protected choose(value: string): void {
    this.form.state.setValue(this.fieldName(), value);
  }
}
