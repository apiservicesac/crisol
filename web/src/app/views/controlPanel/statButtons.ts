import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { ArchButtonRunner } from '../../core/actions/archButtonRunner';
import { ArchButtonHost } from '../../core/actions/archButtonHost';
import { FieldPresentation } from '../../core/format/fieldPresentation';
import type { ArchElement } from '../../core/api/types/viewArch';
import { ExpressionEvaluator } from '../../core/arch/expressions/expressionEvaluator';
import { FieldFormatter } from '../../core/format/fieldFormatter';
import { ArchElementReader } from '../../core/arch/archElementReader';
import { FormContext } from '../form/host/formContext';
import { MenuTrigger } from '@angular/aria/menu';
import { TranslocoPipe } from '@jsverse/transloco';
import { FontAwesomeIcon } from '../../design/icon/fontAwesomeIcon';
import { Icon } from '../../design/icon/icon';
import { MenuItem } from '../../design/menu/menuItem';
import { MenuPanel } from '../../design/menu/menuPanel';

/**
 * Smart buttons of `<div name="button_box">` across the top of the sheet, right aligned and split by hairlines: the
 * button's icon (`icon="fa-truck"`) on the left, its figure in the accent
 * (the button's field) over its label; past the first ones, the rest go to a More menu.
 */
@Component({
  selector: 'crisol-stat-buttons',
  imports: [Icon, MenuItem, MenuPanel, MenuTrigger, TranslocoPipe],
  template: `
    @for (button of shownButtons(); track $index) {
      <button
        type="button"
        class="flex h-12 min-w-32.5 items-center gap-2.5 border-l border-line pr-4.5 pl-3.5 text-left text-ink
          transition-colors duration-120 hover:bg-hover"
        [disabled]="form.busy()"
        (click)="run(button.methodName)"
      >
        @if (button.icon; as icon) {
          <crisol-icon class="text-muted" [name]="icon" [size]="20" [strokeWidth]="1.5" />
        }
        <span class="flex flex-col text-sm leading-[1.2] text-muted">
          @if (button.figure) {
            <b class="text-base font-semibold text-accent">{{ button.figure }}</b>
          }
          {{ button.label }}
        </span>
      </button>
    }
    @if (moreButtons().length > 0) {
      <div class="relative">
        <button
          type="button"
          ngMenuTrigger
          class="flex h-12 items-center gap-1 border-l border-line px-3.5 text-sm text-muted hover:bg-hover"
          [menu]="panel.menu"
        >
          {{ 'statButtons.more' | transloco }}<crisol-icon name="chevronDown" [size]="14" />
        </button>
        <crisol-menu-panel #panel width="w-56" align="end" (itemSelected)="run($event ?? '')">
          @for (button of moreButtons(); track $index) {
            <crisol-menu-item [value]="button.methodName" [disabled]="form.busy()">
              @if (button.icon; as icon) {
                <crisol-icon class="text-muted" [name]="icon" [size]="16" />
              }
              <span class="flex-1">{{ button.label }}</span>
              <b>{{ button.figure }}</b>
            </crisol-menu-item>
          }
        </crisol-menu-panel>
      </div>
    }
  `,
  host: {
    class: '-mx-6 -mt-5.5 mb-4 flex flex-wrap justify-end border-b border-line empty:hidden max-md:-mx-4',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class StatButtons {
  /** The buttons shown before the More menu takes the rest (Odoo moves them as the screen narrows). */
  private static readonly shownCount = 3;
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
          icon: FontAwesomeIcon.of([button.attrs['icon'] ?? '']),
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

  /** With one button too many, all show: a More menu holding a single button saves nothing. */
  protected readonly shownButtons = computed(() =>
    this.buttons().length > StatButtons.shownCount + 1
      ? this.buttons().slice(0, StatButtons.shownCount)
      : this.buttons(),
  );
  protected readonly moreButtons = computed(() => this.buttons().slice(this.shownButtons().length));

  protected run(methodName: string): void {
    if (methodName) {
      void this.runner.runObject(methodName, {}, this.host);
    }
  }
}
