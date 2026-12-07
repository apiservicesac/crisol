import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { isRecordObject } from '../../../core/api/narrow';
import type { ArchElement } from '../../../core/api/types/viewArch';
import { evaluateExpression } from '../../../core/arch/expressions/expressionEvaluator';
import { Button } from '../../../design/button/button';
import type { IconName } from '../../../design/icon/iconSet';
import { IconButton } from '../../../design/iconButton/iconButton';
import { ActionResolver } from '../../../core/router/actionResolver';
import { ActionRunner } from '../../../core/actions/actionRunner';
import { FormContext } from '../host/formContext';

/**
 * `<button type="object">`: saves the record if needed, then calls the method with its `context` (Odoo's
 * `context="{'password': password}"`) as arguments. `<button type="action">` opens the window action the server put
 * in `name` (Odoo's `%(module.action)d`). A button with only a Font Awesome icon (`class="fa fa-globe"`) shows the
 * matching Lucide icon, titled by its `title`.
 */
@Component({
  selector: 'crisol-button-node',
  imports: [Button, IconButton],
  template: `
    @if (icon(); as icon) {
      <button
        crisol-icon-button
        type="button"
        variant="accent"
        size="sm"
        [icon]="icon"
        [iconSize]="16"
        [label]="node().attrs['title'] ?? node().attrs['aria-label'] ?? ''"
        [disabled]="form.busy()"
        (click)="run()"
      ></button>
    } @else {
      <button
        crisol-button
        type="button"
        [variant]="highlighted() ? 'primary' : 'soft'"
        [disabled]="form.busy()"
        (click)="run()"
      >
        {{ node().attrs['string'] ?? node().attrs['name'] }}
      </button>
    }
  `,
  host: { class: 'contents' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ButtonNode {
  /** The Font Awesome classes of Odoo's archs and the Lucide icon drawn for each. */
  private static readonly fontAwesomeIcons: Readonly<Record<string, IconName>> = { 'fa-globe': 'globe' };

  protected readonly form = inject(FormContext);
  private readonly actionResolver = inject(ActionResolver);
  private readonly actionRunner = inject(ActionRunner);
  readonly node = input.required<ArchElement>();
  protected readonly icon = computed<IconName | null>(() => {
    if (this.node().attrs['string'] !== undefined) {
      return null;
    }
    const classes = (this.node().attrs['class'] ?? '').split(/\s+/);
    return classes.map((name) => ButtonNode.fontAwesomeIcons[name]).find((name) => name !== undefined) ?? null;
  });
  protected readonly highlighted = computed(() => {
    const classes = this.node().attrs['class'] ?? '';
    return classes.includes('oe_highlight') || classes.includes('btn-primary');
  });

  protected run(): void {
    const methodName = this.node().attrs['name'];
    if (this.node().attrs['type'] === 'object' && methodName) {
      const context = evaluateExpression(this.node().attrs['context'], this.form.state.values());
      void this.form.runObjectButton(methodName, isRecordObject(context) ? context : {});
    }
    const action = this.node().attrs['type'] === 'action' ? this.actionResolver.byId(Number(methodName)) : null;
    if (action) {
      void this.actionRunner.openAction(action);
    }
  }
}
