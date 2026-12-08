import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { ArchButtonRunner } from '../../core/actions/archButtonRunner';
import { ArchButtonHost } from '../../core/actions/archButtonHost';
import { FieldPresentation } from '../../core/format/fieldPresentation';
import type { ArchElement } from '../../core/api/types/viewArch';
import { ExpressionEvaluator } from '../../core/arch/expressions/expressionEvaluator';
import { FieldFormatter } from '../../core/format/fieldFormatter';
import { ArchElementReader } from '../../core/arch/archElementReader';
import { FormContext } from '../form/host/formContext';

/** Smart buttons of `<div name="button_box">`: a figure (the button's field) over its label. */
@Component({
  selector: 'crisol-stat-buttons',
  template: `
    @for (button of buttons(); track $index) {
      <button
        type="button"
        class="flex items-center gap-2 border-r border-line px-3 py-1 text-left text-sm leading-tight last:border-r-0 hover:bg-sunken"
        [disabled]="form.busy()"
        (click)="run(button.methodName)"
      >
        <span>
          @if (button.figure) {
            <b class="block text-sm text-ink">{{ button.figure }}</b>
          }
          {{ button.label }}
        </span>
      </button>
    }
  `,
  host: { class: 'flex overflow-hidden rounded-md border border-line bg-surface empty:hidden' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class StatButtons {
  protected readonly form = inject(FormContext);
  private readonly runner = inject(ArchButtonRunner);
  private readonly host = inject(ArchButtonHost);
  private readonly formatter = inject(FieldFormatter);
  readonly box = input.required<ArchElement>();

  protected readonly buttons = computed(() =>
    ArchElementReader.children(this.box())
      .filter(
        (button) =>
          button.tag === 'button' &&
          !ExpressionEvaluator.evaluateModifier(button.attrs['invisible'], this.form.state.values()),
      )
      .map((button) => {
        const figure = ArchElementReader.fields(button)[0];
        const figureField = figure?.attrs['name'] ?? '';
        const field = this.form.fields()[figureField];
        return {
          methodName: button.attrs['name'] ?? '',
          label: button.attrs['string'] ?? '',
          figure:
            figure && field
              ? this.formatter.format(
                  this.form.state.values()[figureField],
                  FieldPresentation.of(figure, field),
                  this.form.state.values(),
                )
              : '',
        };
      }),
  );

  protected run(methodName: string): void {
    if (methodName) {
      void this.runner.runObject(methodName, {}, this.host);
    }
  }
}
